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

## Connexion

Comptes de démonstration (fictifs) :

| Identifiant | Mot de passe                | Personne                 |
|-------------|-----------------------------|--------------------------|
| `nbenali`   | `Bellevue-Pharmacien-2026`  | Nadia Benali, pharmacien |
| `lgarcia`   | `Bellevue-Preparateur-2026` | Léo Garcia, préparateur  |

- `POST /api/comptoir/connexion` `{"identifiant","motDePasse"}` : mot de passe vérifié avec Argon2id
  (jamais stocké en clair), puis cookie `SESSION` : jeton aléatoire de 256 bits, `HttpOnly`,
  `SameSite=Strict`, `Path=/api`, `Secure`, expiré après 30 minutes sans activité.
- Même réponse 401 pour un identifiant inconnu et un mauvais mot de passe (temps de calcul identique).
- 5 mots de passe faux pour un identifiant : 429 pendant 60 s.
- `POST /api/comptoir/deconnexion` : ferme la session et efface le cookie.
- Chaque connexion crée un nouveau jeton et ferme l'ancien.

`Secure` est accepté en HTTP sur `localhost` / `127.0.0.1` par les navigateurs. Pour un accès en HTTP
depuis une autre adresse : `COOKIE_SECURE=0`.

### Jetons de test (curl de l'énoncé, scan ZAP)

`SESSIONS_DE_TEST=1 cargo run` ajoute deux sessions fixes, sans mot de passe :
`SESSION=essai` (pharmacien) et `SESSION=preparateur`. Elles servent aux `curl` de l'énoncé et au scan
ZAP. **Jamais en production** : ce sont des portes d'entrée sans mot de passe. Désactivées par défaut
(et dans Docker).

## Ordonnances de démonstration (fictives)

| Code           | Compte patient | Cas                                                    |
|----------------|----------------|--------------------------------------------------------|
| `K7QM3XWP9TDA` | `cleroy`       | Camille Leroy, ordonnance simple                       |
| `R3NV8WQ2KMTB` | `hmartin`      | Hugo Martin, à renouveler, délivrance 2 sur 3 possible |
| `ATTN6KQ3VWZH` | `amartin`      | Alex Martin, à renouveler, pas avant le 04/01/2027     |
| `ANNV7QX4PLDE` | `yferrand`     | Yanis Ferrand, annulée par le médecin (410 `annulee`)  |
| `EXPR5TZ9HWCG` | `imarchand`    | Inès Marchand, expirée (410 `expiree`)                 |

Les données sont en mémoire : un redémarrage remet tout à zéro.

## Espace patient (écran 2) : le QR code qui se détruit

L'écran 2 de l'énoncé (MediSlot, la patiente et son code) est simulé ici pour la démonstration.
Mot de passe de chaque compte patient ci-dessus : `MediSlot-Patient-2026` (fictif).

- `POST /api/patient/connexion` `{"identifiant","motDePasse"}` : Argon2id, 5 essais puis 429, cookie
  `SESSION_PATIENT` (`HttpOnly`, `SameSite=Strict`, `Path=/api/patient`, `Secure`).
  Sessions séparées : ce cookie n'ouvre pas le comptoir, et `SESSION` n'ouvre pas l'espace patient.
- `POST /api/patient/deconnexion` : 204.
- `GET /api/patient/ordonnances` : les ordonnances de la patiente connectée seulement (le compte vient
  de la session). Ni téléphone, ni motif. Le champ `code` (le contenu du QR code) n'est présent que tant
  qu'il peut servir.

**Destruction** : à la dernière délivrance, ou quand le médecin annule, MediSlot efface le code en clair
(`code = None`) ; une ordonnance expirée (3 mois) perd son code à la lecture suivante. Le QR code ne peut
plus être affiché. Le hachage du code reste : rescanné au comptoir, il donne 409 `deja-delivree` ou
410 `annulee` / `expiree`, jamais l'ordonnance. Une ordonnance à renouveler garde son code jusqu'à la
dernière délivrance.

## Ce que le back garantit

- Session obligatoire (cookie `SESSION`, posé par la connexion) ; le rôle vient de la session, jamais de la requête (401, 403).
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
cargo test                  # 39 tests : F1–F9, F20, F21, rôles, limite d'essais, double délivrance, connexion, espace patient
cargo clippy --all-targets
```

Vérifier les réponses contre le contrat (Prism en proxy validant) :

```bash
SESSIONS_DE_TEST=1 ADRESSE=127.0.0.1:8080 cargo run &
npx @stoplight/prism-cli proxy ../pharmarelais-comptoir.openapi.json http://127.0.0.1:8080 -p 4011 --errors
```
