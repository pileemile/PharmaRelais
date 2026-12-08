# PharmaRelais · front du comptoir (écrans 3 et 4)

Angular 22 (standalone, zoneless, signals). Le front n'appelle que `/api/comptoir/*` ; aucune clé MediSlot ici.

## Lancer

```bash
# 1. Serveur simulé, depuis le dossier PharmaRelais/
npx @stoplight/prism-cli mock --cors=false -p 4010 pharmarelais-comptoir.openapi.json

# 2. Front, depuis PharmaRelais/front/
npm start            # http://localhost:4200, /api relayé vers 127.0.0.1:4010 (proxy.conf.json)
```

Ouvrir http://localhost:4200 : la page de connexion s'affiche.
- Avec le back Rust : `nbenali` / `Bellevue-Pharmacien-2026` (pharmacien) ou `lgarcia` / `Bellevue-Preparateur-2026`
  (préparateur).
- Avec Prism : n'importe quel identifiant et mot de passe (Prism renvoie l'exemple et pose un cookie).

## Forcer une réponse de Prism (dev uniquement)

Dans la console du navigateur, une valeur d'en-tête `Prefer` par route :

```js
window.prefer = { moi: 'example=preparateur' }                     // jouer le préparateur (Prism)
window.prefer = { recherche: 'code=429' }                          // décompte Retry-After
window.prefer = { recherche: 'example=renouvelable', delivrance: 'example=renouvelable' }
window.prefer = { recherche: 'example=renouvelableAttente' }       // « Pas avant le … »
window.prefer = { delivrance: 'code=409, example=tropTot' }
window.prefer = { delivrance: 'code=410, example=annulee' }        // badge « Annulée »
window.prefer = { delivrance: 'code=403' }
delete window.prefer
```

Cet intercepteur n'est pas inclus dans `ng build`.

## Tests

```bash
npx ng test --watch=false   # saisie du code, renouvellement, erreurs problem+json
npx ng build
```

## Règles tenues

- Pas de liste d'ordonnances : on ne retrouve une ordonnance qu'avec son code (F7, F14).
- Code de 12 caractères sans 0/O/1/I, affiché par 4, envoyé sans espace (F13).
- L'ordonnance trouvée reste en mémoire : `/comptoir/ordonnance` n'a pas d'identifiant, un rechargement ramène à `/comptoir` (F16).
- L'écran 4 n'affiche que la réponse : ni téléphone, ni motif, ni identifiant (F17).
- Bouton selon `/moi`, mais 403, 409 et 410 sont toujours affichés (F18, F19) ; `type` lu pour « Annulée » (F23).
- Messages d'erreur = `title` (+ `detail`) du problem+json (F15).
