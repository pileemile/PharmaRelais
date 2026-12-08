# F25 · Scan OWASP ZAP du contrat du comptoir

Rapport à rendre : [`rapport_zap.html`](rapport_zap.html) (scan du serveur simulé Prism, comme demandé).
Pour comparaison : [`rapport_zap_back_rust.html`](rapport_zap_back_rust.html) (même scan, sur le back Rust de `back/`).

## Résultats

| Cible scannée | Premier scan | Après corrections |
|---|---|---|
| Prism (`rapport_zap.html`) | FAIL 0 · **WARN 2** · PASS 118 | FAIL 0 · **WARN 0** · PASS 120 |
| Back Rust (`rapport_zap_back_rust.html`) | FAIL 0 · **WARN 1** · PASS 119 | FAIL 0 · **WARN 0** · PASS 120 |

## Alertes trouvées : qui les provoquait, ce que le vrai back doit faire, correction

| Alerte | Où | Qui la provoquait | Ce que le vrai back doit faire | Correction |
|---|---|---|---|---|
| **X-Content-Type-Options Header Missing** [10021], risque faible | Prism : `/connexion`, `/moi`, `/recherche`, `/ordonnances/{id}/delivrance` (200) | **Contrat + Prism** : le contrat ne déclarait aucun en-tête de sécurité, Prism n'en envoyait donc pas. | Envoyer `X-Content-Type-Options: nosniff` sur toutes les réponses : un navigateur ne doit jamais interpréter une réponse JSON (données de santé) comme du HTML ou du script. | **Contrat** : l'en-tête est déclaré (avec `Cross-Origin-Resource-Policy` et `Cache-Control`) sur les 16 réponses ; Prism le renvoie, même sur les 400 qu'il génère. Le back Rust l'envoie déjà (`back/src/lib.rs`, `entetes_securite`). |
| **Cross-Domain Misconfiguration** [10098], risque moyen | Prism : toutes les routes | **Prism** : il répond `Access-Control-Allow-Origin: *` par défaut. N'importe quel site pourrait alors lire les réponses depuis le navigateur d'un poste du comptoir. | Ne pas envoyer d'en-tête CORS : le front passe par la même origine (proxy en dev, nginx en Docker). Si une autre origine devait un jour appeler l'API : liste blanche explicite, jamais `*`, surtout avec un cookie de session. | **Prism lancé avec `--cors=false`** (README du front, `compose.yaml`, commande ci-dessous). Le back Rust n'envoie aucun en-tête CORS (vérifié par un test). Un préflight `OPTIONS` d'un autre site reçoit 405. |
| **Cross-Origin-Resource-Policy Header Missing or Invalid** [90004], risque faible | Back Rust : `/moi`, `/recherche`, `/ordonnances/{id}/delivrance` (200) | **Back Rust** (première version) : l'en-tête manquait. | Envoyer `Cross-Origin-Resource-Policy: same-origin` : une autre origine ne peut pas charger les réponses (fuites de type Spectre / XS-Leaks). | **Back** : en-tête ajouté sur toutes les réponses, vérifié par des tests (`tests/comptoir.rs`), succès comme erreurs. Désormais aussi déclaré dans le contrat. |

## Ce que le scan a appris sur le contrat

Au premier scan, ZAP appelait `/api/comptoir/ordonnances/{id}/delivrance` avec `{id}` **tel quel** : toutes ses requêtes recevaient 400, et la délivrance n'était donc jamais vraiment testée. ZAP ne lisait pas le paramètre `id` déclaré au niveau du chemin.
Correction du **contrat** : le paramètre est déclaré dans chaque opération, avec un exemple (UUID) dans son schéma. ZAP appelle maintenant la délivrance (200) et la demande de validation (202).

Le contrat déclare aussi, sur chaque réponse, les en-têtes de sécurité que le vrai back doit envoyer. Le contrat sert ainsi de cahier des charges.

Le contrat passe toujours `redocly lint`. Prism refuse toujours l'id `3187`, le code court, le champ en trop et l'absence de cookie.

## Ce que le scan ne voit pas

Prism n'a pas d'état : ZAP ne peut tester ni **les rôles** (403 préparateur), ni **la limite d'essais** (429), ni **la double délivrance** (409). Ces trois défauts sont testés sur le vrai back : `back/tests/comptoir.rs` (`f6_le_preparateur_ne_peut_pas_delivrer`, `f9_trop_d_essais_bloque_avec_retry_after`, `f9_double_clic_simultane_une_seule_delivrance`). La connexion (mots de passe, limite d'essais, expiration du jeton) est testée dans `back/tests/connexion.rs`.

ZAP scanne l'API décrite par le contrat, pas les pages du front servies par nginx (CSP, en-têtes) : elles relèvent d'un autre scan (`zap-baseline.py` sur http://localhost:8080).

## Commandes

Sous Linux, `host.docker.internal` n'existe pas d'office : il faut ajouter `--add-host=host.docker.internal:host-gateway`.

```bash
# 1. Serveur à scanner, sur toutes les interfaces (pour que le conteneur le voie)
npx @stoplight/prism-cli mock pharmarelais-comptoir.openapi.json --cors=false -h 0.0.0.0 -p 4010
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
