# PharmaRelais

TP « des écrans au contrat d'API » : front du comptoir (écrans 3 et 4), back du comptoir, contrat.

| Dossier / fichier                    | Contenu                                         |
|--------------------------------------|-------------------------------------------------|
| `pharmarelais-comptoir.openapi.json` | Contrat du comptoir (OpenAPI 3.1)               |
| `front/`                             | Front Angular (voir `front/README.md`)          |
| `back/`                              | Back Rust, MediSlot simulé (voir `back/README.md`) |
| `securite/zap/`                      | Scan OWASP ZAP (F25) et explication des alertes |

## Lancer avec Docker

```bash
docker compose up --build -d     # front + back Rust
```

Ouvrir http://localhost:8080 : l'accueil propose le comptoir ou l'espace patient (comptes ci-dessous).

## Comptes de test

Personnes et données fictives. Les comptes n'existent que dans le back Rust : avec Prism, n'importe quel
identifiant et mot de passe passent au comptoir, et l'espace patient n'existe pas.

**Comptoir PharmaRelais** (écrans 3 et 4) : http://localhost:8080/connexion

| Identifiant | Mot de passe                | Personne                 | Peut                               |
|-------------|-----------------------------|--------------------------|------------------------------------|
| `nbenali`   | `Bellevue-Pharmacien-2026`  | Nadia Benali, pharmacien | délivrer                           |
| `lgarcia`   | `Bellevue-Preparateur-2026` | Léo Garcia, préparateur  | demander la validation (pas délivrer) |

**Espace patient MediSlot** (écran 2, un QR code par ordonnance) : http://localhost:8080/patient/connexion

| Identifiant | Mot de passe            | Patient       | Code de l'ordonnance | Cas                                            |
|-------------|-------------------------|---------------|----------------------|------------------------------------------------|
| `cleroy`    | `MediSlot-Patient-2026` | Camille Leroy | `K7QM3XWP9TDA`       | ordonnance simple : QR code visible            |
| `hmartin`   | `MediSlot-Patient-2026` | Hugo Martin   | `R3NV8WQ2KMTB`       | à renouveler, délivrance 2 sur 3 possible      |
| `amartin`   | `MediSlot-Patient-2026` | Alex Martin   | `ATTN6KQ3VWZH`       | à renouveler, pas avant le 04/01/2027 (409)    |
| `yferrand`  | `MediSlot-Patient-2026` | Yanis Ferrand | `ANNV7QX4PLDE`       | annulée par le médecin : QR code détruit (410) |
| `imarchand` | `MediSlot-Patient-2026` | Inès Marchand | `EXPR5TZ9HWCG`       | expirée : QR code détruit (410)                |

Le QR code contient le code de l'ordonnance et se détruit quand le code ne sert plus : délivrée,
annulée ou expirée. Pour le voir : un onglet sur l'espace patient en `cleroy`, un autre au comptoir en
`nbenali`, saisir `K7QM3XWP9TDA` puis « Délivrer » ; dans les 10 s, le QR code disparaît.
Les données sont en mémoire : redémarrer le back (`docker compose restart back`) remet tout à zéro.

Jetons de test sans mot de passe (`SESSION=essai`, `SESSION=preparateur`) pour les `curl` et le scan
ZAP : seulement hors Docker, avec `SESSIONS_DE_TEST=1` (voir `back/README.md`).

## Lancer avec le serveur simulé Prism

Même front branché sur le serveur simulé Prism à la place du back :

```bash
API_URL=http://prism:4010 docker compose --profile prism up --build -d
```

Le front de production n'a pas l'intercepteur `window.prefer` : pour forcer une réponse de Prism,
utiliser `curl` avec l'en-tête `Prefer`, ou le front en mode développement (`npm start` dans `front/`).

Arrêter : `docker compose --profile prism down`.

## Ce que font les conteneurs

- **front** : build Angular de production servi par nginx (non root, port 8080). nginx relaie `/api`
  vers le back : une seule origine, pas de CORS, le cookie `SESSION` suit. CSP stricte
  (`script-src 'self'`, aucune ressource externe), `X-Frame-Options: DENY`, `no-store` sur l'application.
- **back** : binaire Rust dans une image distroless (sans shell, non root, ~40 Mo).
  Non publié sur la machine : seul nginx le joint.
- **prism** (profil `prism`) : serveur simulé lancé sur le contrat.

## Sans Docker

```bash
cd back && cargo run                      # API sur 127.0.0.1:4010 (ou Prism, voir front/README.md)
cd front && npm start                     # http://localhost:4200, /api relayé vers 4010
```
