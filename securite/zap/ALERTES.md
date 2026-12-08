# F25 · Scan OWASP ZAP du contrat du comptoir

Rapport à rendre : [`rapport_zap.html`](rapport_zap.html) (scan du serveur simulé Prism, comme demandé).
Pour comparaison : [`rapport_zap_back_rust.html`](rapport_zap_back_rust.html) (même scan, sur le back Rust de `back/`).

## Résultats

| Cible scannée                   | FAIL | WARN | PASS |
|---------------------------------|-----:|-----:|-----:|
| Prism (`rapport_zap.html`)      |    0 |    2 |  118 |
| Back Rust (`rapport_zap_back_rust.html`) | 0 | 0 | 120 |

## Alertes du rapport (Prism) : qui la provoque, ce que le vrai back doit faire

| Alerte | Routes touchées | Qui la provoque | Ce que le vrai back doit faire |
|---|---|---|---|
| **X-Content-Type-Options Header Missing** [10021], risque faible | `/connexion`, `/moi`, `/recherche`, `/ordonnances/{id}/delivrance` (réponses 200) | **Prism** : il n'ajoute pas cet en-tête. Ni le contrat ni le front n'y sont pour quelque chose. | Envoyer `X-Content-Type-Options: nosniff` sur toutes les réponses, pour qu'un navigateur n'interprète jamais une réponse JSON (données de santé) comme du HTML ou du script. Fait dans le back Rust (`back/src/lib.rs`, `entetes_securite`). |
| **Cross-Domain Misconfiguration** [10098], risque moyen | toutes les routes, connexion et déconnexion comprises | **Prism** : il répond `Access-Control-Allow-Origin: *` (CORS ouvert) par défaut. N'importe quel site pourrait alors lire les réponses depuis le navigateur d'un poste du comptoir. | Ne pas envoyer d'en-tête CORS du tout. Le front passe par la même origine (proxy en dev, même domaine en prod), il n'en a pas besoin. Si une autre origine devait un jour appeler l'API : liste blanche explicite, jamais `*`, surtout avec un cookie de session. Fait dans le back Rust (aucun en-tête CORS, vérifié par un test). |

## Alerte apparue sur le back Rust, puis corrigée

| Alerte | Qui la provoquait | Correction |
|---|---|---|
| **Cross-Origin-Resource-Policy Header Missing or Invalid** [90004], risque faible | **Back Rust** (première version) : l'en-tête manquait. Elle n'apparaissait pas sur Prism, masquée par son CORS ouvert. | Ajout de `Cross-Origin-Resource-Policy: same-origin` : une autre origine ne peut pas charger les réponses (protection contre les fuites de type Spectre / XS-Leaks). Vérifié par un test (`tests/comptoir.rs`). Nouveau scan : 0 alerte. |

Le back Rust ajoute aussi `Cache-Control: no-store` (ne pas garder d'ordonnance dans un cache) et `Referrer-Policy: no-referrer`.

## Ce que le scan a appris sur le contrat

Au premier scan, ZAP appelait `/api/comptoir/ordonnances/{id}/delivrance` avec `{id}` **tel quel** : toutes ses requêtes recevaient 400, et la délivrance n'était donc jamais vraiment testée. ZAP ne lisait pas le paramètre `id` déclaré au niveau du chemin.
Correction du **contrat** : le paramètre est déclaré dans chaque opération, avec un exemple (UUID) dans son schéma. ZAP appelle maintenant la délivrance (200) et la demande de validation (202). Le contrat passe toujours `redocly lint` et Prism refuse toujours l'id `3187`, le code court et l'absence de cookie.

## Ce que le scan ne voit pas

Prism n'a pas d'état : ZAP ne peut tester ni **les rôles** (403 préparateur), ni **la limite d'essais** (429), ni **la double délivrance** (409). Ces trois défauts sont testés sur le vrai back : `back/tests/comptoir.rs` (`f6_le_preparateur_ne_peut_pas_delivrer`, `f9_trop_d_essais_bloque_avec_retry_after`, `f9_double_clic_simultane_une_seule_delivrance`).

Le front n'est pas scanné ici. Ses propres protections (pas d'identifiant dans l'adresse, pas de secret dans le bundle) relèvent de F16 et F26.

## Commandes

Sous Linux, `host.docker.internal` n'existe pas d'office : il faut ajouter `--add-host=host.docker.internal:host-gateway`.

```bash
# 1. Serveur à scanner, sur toutes les interfaces (pour que le conteneur le voie)
npx @stoplight/prism-cli mock pharmarelais-comptoir.openapi.json -h 0.0.0.0 -p 4010
#    ou le back Rust (jetons de test pour que ZAP soit connecté avec SESSION=essai) :
#    SESSIONS_DE_TEST=1 ADRESSE=0.0.0.0:4010 cargo run --manifest-path back/Cargo.toml

# 2. Scan, depuis la racine du dépôt
docker run --rm --add-host=host.docker.internal:host-gateway \
  -v "$PWD:/zap/wrk:rw" -t zaproxy/zap-stable \
  zap-api-scan.py -f openapi \
  -t /zap/wrk/pharmarelais-comptoir.openapi.json \
  -O http://host.docker.internal:4010 \
  -r securite/zap/rapport_zap.html \
  -z "-config replacer.full_list(0).description=session \
      -config replacer.full_list(0).enabled=true \
      -config replacer.full_list(0).matchtype=REQ_HEADER \
      -config replacer.full_list(0).matchstr=Cookie \
      -config replacer.full_list(0).regex=false \
      -config replacer.full_list(0).replacement=SESSION=essai"
```
