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

Ouvrir http://localhost:8080 : l'accueil propose le comptoir ou l'espace patient. Comptoir : `nbenali` / `Bellevue-Pharmacien-2026` (pharmacien) ou
`lgarcia` / `Bellevue-Preparateur-2026` (préparateur). Codes d'ordonnance de démonstration : `back/README.md`.
Avec Prism, n'importe quel identifiant et mot de passe passent.

Écran 2 (espace patient MediSlot simulé, un QR code par ordonnance) : http://localhost:8080/patient,
compte `cleroy` / `MediSlot-Patient-2026` (autres comptes : `back/README.md`). Le QR code contient le
code de l'ordonnance et se détruit quand le code ne sert plus : délivrée, annulée ou expirée. Ouvert à
côté du comptoir, il disparaît dans les 10 s qui suivent la délivrance. L'écran 2 n'existe pas avec Prism.

Même front branché sur le serveur simulé Prism à la place du back :

```bash
API_URL=http://prism:4010 docker compose --profile prism up --build -d
```

Le front de production n'a pas l'intercepteur `window.prefer` : pour forcer une réponse de Prism,
utiliser `curl` avec l'en-tête `Prefer`, ou le front en mode développement (`npm start` dans `front/`).

Arrêter : `docker compose --profile prism down`.

### Ce que font les conteneurs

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
