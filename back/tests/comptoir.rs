//! Tests de bout en bout du back, requête HTTP -> réponse, sans réseau.
//! Couvrent F1–F9, F20, F21 et ce que Prism (sans état) ne peut pas montrer :
//! les rôles, la limite d'essais et la double délivrance.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{DateTime, FixedOffset};
use http_body_util::BodyExt;
use pharmarelais_back::comptes::Comptes;
use pharmarelais_back::medislot::memoire::{MediSlotMemoire, jeu_de_demo};
use pharmarelais_back::session::Sessions;
use pharmarelais_back::{Etat, Horloge, application, code};
use serde_json::{Value, json};
use tower::ServiceExt;

const CAMILLE: &str = "6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40";
const CODE_CAMILLE: &str = "K7QM3XWP9TDA";
const HUGO: &str = "0b7e4d21-8c3a-4f6e-a1d5-7e9c2b4f6a18";
const CODE_HUGO: &str = "R3NV8WQ2KMTB";
const CODE_ALEX: &str = "ATTN6KQ3VWZH";
const ALEX: &str = "5d2b7c94-1e3f-4a6b-8c9d-0e1f2a3b4c5d";
const CODE_ANNULEE: &str = "ANNV7QX4PLDE";
const ANNULEE: &str = "9a4e1c7b-2d5f-4b8a-b3e6-0c1d2e3f4a5b";
const CODE_EXPIREE: &str = "EXPR5TZ9HWCG";

const PHARMACIEN: &str = "SESSION=essai";
const PREPARATEUR: &str = "SESSION=preparateur";

fn horloge_fixe(iso: &'static str) -> Horloge {
    let instant: DateTime<FixedOffset> = DateTime::parse_from_rfc3339(iso).unwrap();
    Arc::new(move || instant)
}

fn app_le(iso: &'static str) -> Router {
    let horloge = horloge_fixe(iso);
    let medislot = MediSlotMemoire::new(jeu_de_demo(), horloge.clone());
    application(Arc::new(Etat::new(medislot, Comptes::default(), Sessions::default().avec_jetons_de_test(), horloge)))
}

fn app() -> Router {
    app_le("2026-12-09T10:42:00+01:00")
}

struct Reponse {
    status: StatusCode,
    entetes: axum::http::HeaderMap,
    corps: Value,
}

async fn envoyer(app: &Router, methode: &str, uri: &str, cookie: Option<&str>, corps: Option<&str>) -> Reponse {
    let mut req = Request::builder().method(methode).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let req = match corps {
        Some(c) => req.header(header::CONTENT_TYPE, "application/json").body(Body::from(c.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let rep = app.clone().oneshot(req).await.unwrap();
    let status = rep.status();
    let entetes = rep.headers().clone();
    let octets = rep.into_body().collect().await.unwrap().to_bytes();
    let corps = if octets.is_empty() { Value::Null } else { serde_json::from_slice(&octets).unwrap() };
    Reponse { status, entetes, corps }
}

async fn rechercher(app: &Router, cookie: &str, code: &str) -> Reponse {
    envoyer(app, "POST", "/api/comptoir/recherche", Some(cookie), Some(&json!({ "code": code }).to_string())).await
}

async fn delivrer(app: &Router, cookie: &str, id: &str, code: &str) -> Reponse {
    let uri = format!("/api/comptoir/ordonnances/{id}/delivrance");
    envoyer(app, "POST", &uri, Some(cookie), Some(&json!({ "code": code }).to_string())).await
}

async fn demander(app: &Router, cookie: &str, id: &str, code: &str) -> Reponse {
    let uri = format!("/api/comptoir/ordonnances/{id}/demande-validation");
    envoyer(app, "POST", &uri, Some(cookie), Some(&json!({ "code": code }).to_string())).await
}

fn assert_probleme(r: &Reponse, status: u16, type_: &str) {
    assert_eq!(r.status.as_u16(), status, "corps : {}", r.corps);
    assert_eq!(r.entetes[header::CONTENT_TYPE], "application/problem+json");
    assert_eq!(r.corps["type"], type_);
    assert_eq!(r.corps["status"], status);
    assert!(r.corps["title"].is_string());
}

#[test]
fn les_codes_de_demo_respectent_le_format() {
    for c in [CODE_CAMILLE, CODE_HUGO, CODE_ALEX, CODE_ANNULEE, CODE_EXPIREE] {
        assert!(code::est_valide(c), "{c}");
    }
}

#[tokio::test]
async fn f1_moi_donne_le_role_de_la_session() {
    let app = app();
    let r = envoyer(&app, "GET", "/api/comptoir/moi", Some(PHARMACIEN), None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.corps, json!({"nom":"Nadia Benali","role":"PHARMACIEN","pharmacie":"Pharmacie Bellevue"}));

    let r = envoyer(&app, "GET", "/api/comptoir/moi", Some(PREPARATEUR), None).await;
    assert_eq!(r.corps["role"], "PREPARATEUR");
}

#[tokio::test]
async fn f2_recherche_renvoie_seulement_l_utile() {
    let r = rechercher(&app(), PHARMACIEN, CODE_CAMILLE).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        r.corps,
        json!({
            "id": CAMILLE,
            "patient": {"nom":"Leroy","prenom":"Camille","dateNaissance":"1991-03-14"},
            "prescripteur": {"nom":"Dr Julien Roche","specialite":"cardiologue","rpps":"10000000000"},
            "emiseLe": "2026-12-08",
            "valableJusquAu": "2027-03-08",
            "lignes": [
                {"medicament":"Bisoprolol 2,5 mg","posologie":"1 comprimé le matin","duree":"30 jours"},
                {"medicament":"Atorvastatine 10 mg","posologie":"1 comprimé le soir","duree":"90 jours"}
            ],
            "renouvellement": {"total":1,"effectuees":0,"prochaineDes":"2026-12-08"}
        })
    );
    let texte = r.corps.to_string();
    for interdit in ["telephone", "motif", "adresse", "numeroSecu", "statut", "06 00", "Douleurs"] {
        assert!(!texte.contains(interdit), "{interdit} ne doit pas sortir");
    }
    assert_eq!(r.entetes[header::CACHE_CONTROL], "no-store");
    assert_eq!(r.entetes[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(r.entetes["cross-origin-resource-policy"], "same-origin");
    assert!(r.entetes.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).is_none(), "pas de CORS ouvert");
}

#[tokio::test]
async fn f3_f4_f5_corps_et_identifiant_invalides() {
    let app = app();
    let corps_en_trop = json!({"code": CODE_CAMILLE, "status": "DELIVREE"}).to_string();
    let r = envoyer(&app, "POST", "/api/comptoir/recherche", Some(PHARMACIEN), Some(&corps_en_trop)).await;
    assert_probleme(&r, 400, "/erreurs/invalide");

    assert_probleme(&rechercher(&app, PHARMACIEN, "4821").await, 400, "/erreurs/invalide");
    assert_probleme(&delivrer(&app, PHARMACIEN, "3187", CODE_CAMILLE).await, 400, "/erreurs/invalide");

    let uri = format!("/api/comptoir/ordonnances/{CAMILLE}/delivrance");
    let r = envoyer(&app, "POST", &uri, Some(PHARMACIEN), Some("{}")).await;
    assert_probleme(&r, 400, "/erreurs/invalide");
}

#[tokio::test]
async fn f5_l_identifiant_seul_ne_suffit_pas() {
    let app = app();
    // Bon UUID, code d'une autre ordonnance.
    assert_probleme(&delivrer(&app, PHARMACIEN, CAMILLE, CODE_HUGO).await, 404, "/erreurs/introuvable");
    // La bonne paire passe.
    let r = delivrer(&app, PHARMACIEN, CAMILLE, CODE_CAMILLE).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        r.corps,
        json!({"id":CAMILLE,"statut":"DELIVREE","numero":1,"restantes":0,"delivreeLe":"2026-12-09T10:42:00+01:00"})
    );
}

#[tokio::test]
async fn f6_le_preparateur_demande_la_validation() {
    let r = demander(&app(), PREPARATEUR, CAMILLE, CODE_CAMILLE).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn f6_le_preparateur_ne_peut_pas_delivrer() {
    let app = app();
    assert_probleme(&delivrer(&app, PREPARATEUR, CAMILLE, CODE_CAMILLE).await, 403, "/erreurs/role");
    // Le refus n'a rien enregistré : le pharmacien peut toujours délivrer.
    assert_eq!(delivrer(&app, PHARMACIEN, CAMILLE, CODE_CAMILLE).await.status, StatusCode::OK);
}

#[tokio::test]
async fn f7_aucune_route_de_liste() {
    let r = envoyer(&app(), "GET", "/api/comptoir/ordonnances", Some(PHARMACIEN), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = envoyer(&app(), "GET", "/api/comptoir/recherche", Some(PHARMACIEN), None).await;
    assert_eq!(r.status, StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn f8_session_obligatoire() {
    let app = app();
    let corps = json!({ "code": CODE_CAMILLE }).to_string();
    let r = envoyer(&app, "POST", "/api/comptoir/recherche", None, Some(&corps)).await;
    assert_probleme(&r, 401, "/erreurs/session");
    let r = envoyer(&app, "GET", "/api/comptoir/moi", Some("SESSION=inconnue"), None).await;
    assert_probleme(&r, 401, "/erreurs/session");
    // Les en-têtes de sécurité du contrat sont aussi sur les erreurs.
    assert_eq!(r.entetes[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(r.entetes["cross-origin-resource-policy"], "same-origin");
    assert_eq!(r.entetes[header::CACHE_CONTROL], "no-store");
    // Plusieurs cookies : on trouve bien SESSION.
    let r = envoyer(&app, "GET", "/api/comptoir/moi", Some("theme=sombre; SESSION=essai"), None).await;
    assert_eq!(r.status, StatusCode::OK);
}

#[tokio::test]
async fn f9_double_delivrance_refusee_sans_dire_ou_ni_quand() {
    let app = app();
    assert_eq!(delivrer(&app, PHARMACIEN, CAMILLE, CODE_CAMILLE).await.status, StatusCode::OK);
    let r = delivrer(&app, PHARMACIEN, CAMILLE, CODE_CAMILLE).await;
    assert_probleme(&r, 409, "/erreurs/deja-delivree");
    assert!(r.corps.get("detail").is_none());
    // Et la recherche le dit aussi.
    assert_probleme(&rechercher(&app, PHARMACIEN, CODE_CAMILLE).await, 409, "/erreurs/deja-delivree");
}

#[tokio::test]
async fn f9_double_clic_simultane_une_seule_delivrance() {
    let app = app();
    let (a, b) = tokio::join!(
        delivrer(&app, PHARMACIEN, CAMILLE, CODE_CAMILLE),
        delivrer(&app, PHARMACIEN, CAMILLE, CODE_CAMILLE)
    );
    let mut codes = [a.status.as_u16(), b.status.as_u16()];
    codes.sort();
    assert_eq!(codes, [200, 409]);
}

#[tokio::test]
async fn f9_trop_d_essais_bloque_avec_retry_after() {
    let app = app();
    for _ in 0..5 {
        assert_probleme(&rechercher(&app, PHARMACIEN, "ZZZZZZZZZZZZ").await, 404, "/erreurs/introuvable");
    }
    // Même un code juste est bloqué pendant la pause.
    let r = rechercher(&app, PHARMACIEN, CODE_CAMILLE).await;
    assert_probleme(&r, 429, "/erreurs/trop-d-essais");
    let secondes: u64 = r.entetes[header::RETRY_AFTER].to_str().unwrap().parse().unwrap();
    assert!((1..=60).contains(&secondes));
    // Le blocage vise la session, pas tout le comptoir.
    assert_eq!(rechercher(&app, PREPARATEUR, CODE_CAMILLE).await.status, StatusCode::OK);
}

#[tokio::test]
async fn f9_un_code_juste_remet_le_compteur_a_zero() {
    let app = app();
    for _ in 0..4 {
        rechercher(&app, PHARMACIEN, "ZZZZZZZZZZZZ").await;
    }
    assert_eq!(rechercher(&app, PHARMACIEN, CODE_CAMILLE).await.status, StatusCode::OK);
    for _ in 0..4 {
        assert_eq!(rechercher(&app, PHARMACIEN, "ZZZZZZZZZZZZ").await.status, StatusCode::NOT_FOUND);
    }
}

#[tokio::test]
async fn f20_renouvellement_mois_par_mois() {
    let app = app();
    let r = rechercher(&app, PHARMACIEN, CODE_HUGO).await;
    assert_eq!(r.corps["renouvellement"], json!({"total":3,"effectuees":1,"prochaineDes":"2026-12-04"}));

    let r = delivrer(&app, PHARMACIEN, HUGO, CODE_HUGO).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        r.corps,
        json!({"id":HUGO,"statut":"A_RENOUVELER","numero":2,"restantes":1,
               "delivreeLe":"2026-12-09T10:42:00+01:00","prochaineDes":"2027-01-04"})
    );

    let r = delivrer(&app, PHARMACIEN, HUGO, CODE_HUGO).await;
    assert_probleme(&r, 409, "/erreurs/trop-tot");
    assert_eq!(r.corps["detail"], "Possible à partir du 04/01/2027.");
}

#[tokio::test]
async fn f20_derniere_delivrance_le_mois_suivant() {
    let app = app_le("2027-01-04T09:00:00+01:00");
    let r = delivrer(&app, PHARMACIEN, ALEX, CODE_ALEX).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.corps["statut"], "DELIVREE");
    assert_eq!(r.corps["numero"], 3);
    assert_eq!(r.corps["restantes"], 0);
    assert!(r.corps.get("prochaineDes").is_none());
}

#[tokio::test]
async fn f20_demande_de_validation_trop_tot() {
    let r = demander(&app(), PREPARATEUR, ALEX, CODE_ALEX).await;
    assert_probleme(&r, 409, "/erreurs/trop-tot");
}

#[tokio::test]
async fn f21_annulee_et_expiree_sont_distinctes() {
    let app = app();
    for r in [
        rechercher(&app, PHARMACIEN, CODE_ANNULEE).await,
        delivrer(&app, PHARMACIEN, ANNULEE, CODE_ANNULEE).await,
        demander(&app, PREPARATEUR, ANNULEE, CODE_ANNULEE).await,
    ] {
        assert_probleme(&r, 410, "/erreurs/annulee");
        assert_eq!(r.corps["title"], "Le prescripteur a annulé cette ordonnance.");
        assert!(!r.corps.to_string().contains("Hypertension"), "pas de motif médical");
    }
    let r = rechercher(&app, PHARMACIEN, CODE_EXPIREE).await;
    assert_probleme(&r, 410, "/erreurs/expiree");
    assert_eq!(r.corps["title"], "Cette ordonnance n'est plus valable.");
}

#[tokio::test]
async fn f21_annulation_entre_la_recherche_et_la_delivrance() {
    let horloge = horloge_fixe("2026-12-09T10:42:00+01:00");
    let medislot = Arc::new(MediSlotMemoire::new(jeu_de_demo(), horloge.clone()));
    let etat = Arc::new(Etat::new(PartageMediSlot(medislot.clone()), Comptes::default(), Sessions::default().avec_jetons_de_test(), horloge));
    let app = application(etat);

    assert_eq!(rechercher(&app, PHARMACIEN, CODE_CAMILLE).await.status, StatusCode::OK);
    medislot.annuler(CAMILLE.parse().unwrap());
    assert_probleme(&delivrer(&app, PHARMACIEN, CAMILLE, CODE_CAMILLE).await, 410, "/erreurs/annulee");
}

/// Partage le faux MediSlot entre le test (qui annule) et le back.
struct PartageMediSlot(Arc<MediSlotMemoire>);

impl pharmarelais_back::medislot::MediSlot for PartageMediSlot {
    async fn rechercher(
        &self,
        code: &str,
    ) -> Result<pharmarelais_back::modele::OrdonnanceComptoir, pharmarelais_back::medislot::RefusMediSlot> {
        self.0.rechercher(code).await
    }

    async fn delivrer(
        &self,
        id: uuid::Uuid,
        code: &str,
        rpps: &str,
        cle: uuid::Uuid,
    ) -> Result<pharmarelais_back::modele::ResultatDelivrance, pharmarelais_back::medislot::RefusMediSlot> {
        self.0.delivrer(id, code, rpps, cle).await
    }
}

impl pharmarelais_back::medislot::EspacePatient for PartageMediSlot {
    async fn ordonnances_du_patient(&self, compte: &str) -> Vec<pharmarelais_back::modele::OrdonnancePatient> {
        self.0.ordonnances_du_patient(compte).await
    }
}
