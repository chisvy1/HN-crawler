use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

// api hacker news 
const HN_TOP_URL: &str = "https://hacker-news.firebaseio.com/v0/topstories.json";
const HN_ITEM_URL: &str = "https://hacker-news.firebaseio.com/v0/item/";
const SENT_IDS_FILE: &str = "sent_ids.json";

// webhook discord, fourni via la variable d'environnement DISCORD_WEBHOOK

#[derive(Debug, Deserialize)]
struct HnItem {
    id: u64,
    title: Option<String>,
    url: Option<String>,
    by: Option<String>,
    score: Option<u32>,
}

#[derive(Serialize, Deserialize, Default)]
struct SentIds {
    ids: Vec<u64>,
}

fn category_color(cat: &str) -> u32 {
    match cat {
        "securite" => 0xE74C3C,
        "rust" => 0xDEA584,
        "ia" => 0x9B59B6,
        "infra" => 0x3498DB,
        "dev" => 0x2ECC71,
        "startup" => 0xF39C12,
        _ => 0x95A5A6, // autres
    }
}

fn categorize(title: &str) -> &'static str {
    let t = title.to_lowercase();
    // ordre important
    if t.contains("security") || t.contains("securite") || t.contains("vulnerability") || t.contains("cve") || t.contains("hack") || t.contains("malware") || t.contains("ransomware") || t.contains("exploit") {
        return "securite";
    }
    if t.contains("rust") || t.contains("cargo") {
        return "rust";
    }
    if t.contains("ai") || t.contains("llm") || t.contains("gpt") || t.contains("machine learning") || t.contains("neural") || t.contains("openai") || t.contains("claude") {
        return "ia";
    }
    if t.contains("kubernetes") || t.contains("docker") || t.contains("aws") || t.contains("cloud") || t.contains("infra") || t.contains("devops") || t.contains("linux") || t.contains("server") {
        return "infra";
    }
    if t.contains("startup") || t.contains("yc ") || t.contains("funding") || t.contains("acquisition") {
        return "startup";
    }
    if t.contains("python") || t.contains("javascript") || t.contains("typescript") || t.contains("programming") || t.contains("code") || t.contains("api") || t.contains("github") {
        return "dev";
    }
    "autres"
}

fn load_sent_ids() -> SentIds {
    if !Path::new(SENT_IDS_FILE).exists() {
        return SentIds::default();
    }
    let content = fs::read_to_string(SENT_IDS_FILE).unwrap_or_default();
    if content.trim().is_empty() {
        return SentIds::default();
    }
    serde_json::from_str(&content).unwrap_or_default()
}

fn save_sent_ids(sent: &SentIds) {
    let json = serde_json::to_string_pretty(sent).expect("json serialize fail");
    fs::write(SENT_IDS_FILE, json).expect("impossible d'ecrire sent_ids.json");
}

fn already_sent(sent: &SentIds, id: u64) -> bool {
    sent.ids.contains(&id)
}

fn fetch_top_ids(client: &reqwest::blocking::Client) -> Vec<u64> {
    let resp = client.get(HN_TOP_URL).send().expect("erreur fetch top stories");
    resp.json().expect("json invalide pour top stories")
}

fn fetch_item(client: &reqwest::blocking::Client, id: u64) -> Option<HnItem> {
    let url = format!("{}{}.json", HN_ITEM_URL, id);
    let resp = client.get(&url).send().ok()?;
    if !resp.status().is_success() { return None; }
    resp.json().ok()
}

fn send_discord_embed(client: &reqwest::blocking::Client, webhook: &str, item: &HnItem, category: &str) -> Result<(), reqwest::Error> {
    let title = item.title.clone().unwrap_or_else(|| "sans titre".to_string());
    let author = item.by.clone().unwrap_or_else(|| "inconnu".to_string());
    let score = item.score.unwrap_or(0);
    // si pas d'url externe on met le lien hn
    let link = item.url.clone().unwrap_or_else(|| format!("https://news.ycombinator.com/item?id={}", item.id));
    let hn_link = format!("https://news.ycombinator.com/item?id={}", item.id);
    let description = format!("par **{}** | score: {} | cat: **{}**", author, score, category);
    let payload = serde_json::json!({
        "username": "HN Crawler",
        "embeds": [{
            "title": title,
            "url": link,
            "description": description,
            "color": category_color(category),
            "fields": [{
                "name": "discussion HN",
                "value": hn_link,
                "inline": false
            }]
        }]
    });
    client.post(webhook).json(&payload).send()?;
    Ok(())
}

fn main() {
    println!("=== HN -> Discord crawler ===");
    let webhook = std::env::var("DISCORD_WEBHOOK").expect("variable d'environnement DISCORD_WEBHOOK manquante");
    let client = reqwest::blocking::Client::new();
    let mut sent = load_sent_ids();
    let top_ids = fetch_top_ids(&client);
    println!("{} top stories trouvés", top_ids.len());
    // on prend les 30 premiers sinon ca spam trop
    let limit = 30;
    let mut new_count = 0;
    for id in top_ids.iter().take(limit) {
        if already_sent(&sent, *id) { continue; }
        let item = match fetch_item(&client, *id) { Some(i) => i, None => { println!("skip item {} (fetch fail)", id); continue; } };
        let title = match &item.title { Some(t) => t.clone(), None => continue };
        let cat = categorize(&title);
        println!("[{}] {} -> {}", cat, item.id, title);
        // petit sleep pour pas se faire rate limit par discord
        match send_discord_embed(&client, &webhook, &item, cat) {
            Ok(_) => { sent.ids.push(*id); new_count += 1; std::thread::sleep(std::time::Duration::from_millis(500)); }
            Err(e) => { eprintln!("discord error pour {}: {}", id, e); }
        }
    }
    save_sent_ids(&sent);
    println!("fini ! {} nouveaux articles envoyés", new_count);
}
