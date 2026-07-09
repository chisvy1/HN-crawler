# HN Discord Crawler

Petit crawler Rust qui récupère les articles Hacker News et les envoie sur un channel Discord.

## Prérequis

- Rust
- Une variable d'environnement `DISCORD_WEBHOOK` contenant l'URL du webhook Discord

## Lancer

```bash
export DISCORD_WEBHOOK="https://discord.com/api/webhooks/..."
cargo run
```

## Fonctionnement

- **Fetch** les top stories via l'API JSON de HN (firebaseio.com).
- Pour chaque article **pas encore envoyé**, récupère le détail (titre, url, auteur, score).
- **Catégorise** par mots‑clés dans le titre (sécurité, rust, IA, infra, dev, startup, autres).
- Envoie un **embed Discord** par article avec une couleur selon la catégorie.
- Sauvegarde les IDs déjà envoyés dans `sent_ids.json` pour ne pas re‑poster.

## Catégories

| Catégorie | Mots‑clés (exemples) | Couleur |
|-----------|----------------------|---------|
| `securite` | security, cve, hack, malware… | rouge |
| `rust`      | rust, cargo                 | orange |
| `ia`        | ai, llm, gpt, openai…       | violet |
| `infra`     | kubernetes, docker, aws, cloud… | bleu |
| `dev`       | python, javascript, programming… | vert |
| `startup`   | startup, funding, acquisition… | jaune |
| `autres`   | tout le reste               | gris |

## Fichiers

- `src/main.rs` — tout le code
- `sent_ids.json` — généré automatiquement, liste des IDs déjà postés
- `Cargo.toml` — dépendances (`reqwest`, `serde`, `serde_json`)
