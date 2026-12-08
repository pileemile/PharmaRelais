# PharmaRelais · back du comptoir (Rust)

BFF du comptoir : sert `/api/comptoir/*` au front, selon le contrat `../pharmarelais-comptoir.openapi.json`.
Seul ce back parle à MediSlot. Ici, MediSlot est **simulé en mémoire** (`src/medislot/memoire.rs`)
derrière le trait `MediSlot`. Un vrai client HTTP (OAuth 2 client credentials, `Idempotency-Key`)
pourra implémenter le même trait sans toucher au reste.

## Lancer

```bash
cargo run                         # écoute sur 127.0.0.1:4010, comme Prism : le proxy du front marche tel quel
ADRESSE=127.0.0.1:8080 cargo run  # autre adresse
```

Prism et ce back ne peuvent pas tourner en même temps sur 4010 : c'est l'un ou l'autre.

## Sessions de démonstration

| Cookie                | Personne                 |
|-----------------------|--------------------------|
| `SESSION=essai`       | Nadia Benali, pharmacien |
| `SESSION=preparateur` | Léo Garcia, préparateur  |

Dans le front : `document.cookie = "SESSION=preparateur"` pour jouer le préparateur.

## Ordonnances de démonstration (fictives)

| Code           | Cas                                                    |
|----------------|--------------------------------------------------------|
| `K7QM3XWP9TDA` | Camille Leroy, ordonnance simple                       |
| `R3NV8WQ2KMTB` | Hugo Martin, à renouveler, délivrance 2 sur 3 possible |
| `ATTN6KQ3VWZH` | Alex Martin, à renouveler, pas avant le 04/01/2027     |
| `ANNV7QX4PLDE` | Yanis Ferrand, annulée par le médecin (410 `annulee`)  |
| `EXPR5TZ9HWCG` | Inès Marchand, expirée (410 `expiree`)                 |

Les données sont en mémoire : un redémarrage remet tout à zéro.

## Ce que le back garantit

- Session obligatoire (cookie `SESSION`) ; le rôle vient de la session, jamais de la requête (401, 403).
- Corps `{"code"}` seul, 12 caractères `^[A-HJ-NP-Z2-9]{12}$` ; identifiant en UUID (400).
- Réponse de recherche réduite : ni téléphone, ni motif, ni adresse (ils existent côté MediSlot et n'en sortent pas).
- Délivrance : identifiant **et** code ; pharmacien seulement ; une clé d'idempotence par délivrance ;
  délivrances sérialisées (pas de double délivrance) ; 409 `deja-delivree` sans dire où ni quand.
- Renouvellement : rang, restantes, `prochaineDes` ; 409 `trop-tot` avant la date.
- 410 distincts `expiree` / `annulee`, sans motif médical.
- 5 codes faux → session bloquée 60 s (429 + `Retry-After`).
- Erreurs en `application/problem+json` ; journal des actions.
- En-têtes sur toutes les réponses : `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`,
  `Cross-Origin-Resource-Policy: same-origin`, `Referrer-Policy: no-referrer`, aucun en-tête CORS
  (scan ZAP : 0 alerte, voir `../securite/zap/ALERTES.md`).

## Tests

```bash
cargo test                  # 21 tests : F1–F9, F20, F21, rôles, limite d'essais, double délivrance
cargo clippy --all-targets
```

Vérifier les réponses contre le contrat (Prism en proxy validant) :

```bash
ADRESSE=127.0.0.1:8080 cargo run &
npx @stoplight/prism-cli proxy ../pharmarelais-comptoir.openapi.json http://127.0.0.1:8080 -p 4011 --errors
```
