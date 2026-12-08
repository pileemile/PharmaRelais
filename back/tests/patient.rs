//! Espace patient (écran 2) : chaque ordonnance porte son code (le QR code), détruit dès qu'il ne sert plus.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use chrono::{DateTime, FixedOffset};
use http_body_util::BodyExt;
use pharmarelais_back::comptes::{Comptes, MDP_PATIENT_DEMO};
use pharmarelais_back::medislot::memoire::{MediSlotMemoire, jeu_de_demo};
use pharmarelais_back::session::Sessions;
use pharmarelais_back::{Etat, Horloge, application};
use serde_json::{Value, json};
use tower::ServiceExt;

const CAMILLE: &str = "6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40";
const CODE_CAMILLE: &str = "K7QM3XWP9TDA";
const HUGO: &str = "0b7e4d21-8c3a-4f6e-a1d5-7e9c2b4f6a18";
const CODE_HUGO: &str = "R3NV8WQ2KMTB";
const PHARMACIEN: &str = "SESSION=essai";

fn app() -> Router {
    let instant: DateTime<FixedOffset> = DateTime::parse_from_rfc3339("2026-12-09T10:42:00+01:00").unwrap();
    let horloge: Horloge = Arc::new(move || instant);
    let medislot = MediSlotMemoire::new(jeu_de_demo(), horloge.clone());
    let mut etat = Etat::new(medislot, Comptes::default(), Sessions::default().avec_jetons_de_test(), horloge);
    etat.comptes_patientes = Comptes::patientes_demo();
    application(Arc::new(etat))
}

async fn envoyer(app: &Router, methode: &str, uri: &str, cookie: Option<&str>, corps: Option<Value>) -> (StatusCode, HeaderMap, Value) {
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
    let (status, entetes) = (rep.status(), rep.headers().clone());
    let octets = rep.into_body().collect().await.unwrap().to_bytes();
    let corps = if octets.is_empty() { Value::Null } else { serde_json::from_slice(&octets).unwrap() };
    (status, entetes, corps)
}

/// Connecte la patiente et renvoie "SESSION_PATIENT=<jeton>".
async fn connecter(app: &Router, compte: &str) -> String {
    let corps = json!({ "identifiant": compte, "motDePasse": MDP_PATIENT_DEMO });
    let (status, entetes, _) = envoyer(app, "POST", "/api/patient/connexion", None, Some(corps)).await;
    assert_eq!(status, StatusCode::OK);
    entetes[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string()
}

async fn ordonnances(app: &Router, cookie: &str) -> Vec<Value> {
    let (status, _, corps) = envoyer(app, "GET", "/api/patient/ordonnances", Some(cookie), None).await;
    assert_eq!(status, StatusCode::OK, "corps : {corps}");
    corps.as_array().unwrap().clone()
}

async fn delivrer_au_comptoir(app: &Router, id: &str, code: &str) -> StatusCode {
    let uri = format!("/api/comptoir/ordonnances/{id}/delivrance");
    envoyer(app, "POST", &uri, Some(PHARMACIEN), Some(json!({ "code": code }))).await.0
}

#[tokio::test]
async fn connexion_pose_un_cookie_reserve_a_l_espace_patient() {
    let app = app();
    let corps = json!({ "identifiant": "cleroy", "motDePasse": MDP_PATIENT_DEMO });
    let (status, entetes, moi) = envoyer(&app, "POST", "/api/patient/connexion", None, Some(corps)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(moi, json!({ "nom": "Camille Leroy" }));
    let set_cookie = entetes[header::SET_COOKIE].to_str().unwrap();
    assert!(set_cookie.starts_with("SESSION_PATIENT="), "{set_cookie}");
    for attribut in ["HttpOnly", "SameSite=Strict", "Path=/api/patient", "Secure"] {
        assert!(set_cookie.contains(attribut), "{attribut} manquant dans {set_cookie}");
    }
}

#[tokio::test]
async fn la_patiente_ne_voit_que_ses_ordonnances_avec_leur_code() {
    let app = app();
    let cookie = connecter(&app, "cleroy").await;
    let liste = ordonnances(&app, &cookie).await;
    assert_eq!(liste.len(), 1);
    let o = &liste[0];
    assert_eq!(o["id"], CAMILLE);
    assert_eq!(o["statut"], "A_DELIVRER");
    assert_eq!(o["code"], CODE_CAMILLE, "le QR code contient le code");
    assert_eq!(o["valableJusquAu"], "2027-03-08");
    let texte = o.to_string();
    for interdit in ["06 00", "Douleurs", "telephone", "motif"] {
        assert!(!texte.contains(interdit), "{interdit} ne doit pas sortir de MediSlot");
    }
}

#[tokio::test]
async fn le_qr_code_est_detruit_apres_la_delivrance() {
    let app = app();
    let cookie = connecter(&app, "cleroy").await;
    assert_eq!(delivrer_au_comptoir(&app, CAMILLE, CODE_CAMILLE).await, StatusCode::OK);

    let o = &ordonnances(&app, &cookie).await[0];
    assert_eq!(o["statut"], "DELIVREE");
    assert!(o.get("code").is_none(), "code détruit : {o}");
    assert_eq!(o["delivreeLe"], "2026-12-09T10:42:00+01:00");

    // Rescanner le même QR code au comptoir : refusé, sans dire où ni quand.
    let (status, _, corps) =
        envoyer(&app, "POST", "/api/comptoir/recherche", Some(PHARMACIEN), Some(json!({ "code": CODE_CAMILLE }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(corps["type"], "/erreurs/deja-delivree");
}

#[tokio::test]
async fn renouvelable_le_code_sert_jusqu_a_la_derniere_delivrance() {
    let app = app();
    let cookie = connecter(&app, "hmartin").await;
    assert_eq!(delivrer_au_comptoir(&app, HUGO, CODE_HUGO).await, StatusCode::OK);

    let o = &ordonnances(&app, &cookie).await[0];
    assert_eq!(o["statut"], "A_RENOUVELER");
    assert_eq!(o["code"], CODE_HUGO, "il reste une délivrance : le QR code reste");
    assert_eq!(o["renouvellement"], json!({ "total": 3, "effectuees": 2, "prochaineDes": "2027-01-04" }));
}

#[tokio::test]
async fn annulee_ou_expiree_pas_de_qr_code() {
    let app = app();
    for (compte, statut) in [("yferrand", "ANNULEE"), ("imarchand", "EXPIREE")] {
        let cookie = connecter(&app, compte).await;
        let o = &ordonnances(&app, &cookie).await[0];
        assert_eq!(o["statut"], statut);
        assert!(o.get("code").is_none(), "{compte} : {o}");
    }
}

#[tokio::test]
async fn les_sessions_patiente_et_comptoir_ne_se_melangent_pas() {
    let app = app();
    let cookie = connecter(&app, "cleroy").await;

    let (status, _, _) = envoyer(&app, "GET", "/api/comptoir/moi", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "une patiente n'ouvre pas le comptoir");
    let (status, _, _) = envoyer(&app, "GET", "/api/patient/ordonnances", Some(PHARMACIEN), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "le comptoir ne lit pas l'espace patient");
    let (status, _, corps) = envoyer(&app, "GET", "/api/patient/ordonnances", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(corps["type"], "/erreurs/session");
}

#[tokio::test]
async fn deconnexion_ferme_la_session_patiente() {
    let app = app();
    let cookie = connecter(&app, "cleroy").await;
    let (status, entetes, _) = envoyer(&app, "POST", "/api/patient/deconnexion", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(entetes[header::SET_COOKIE].to_str().unwrap().contains("Max-Age=0"));
    let (status, _, _) = envoyer(&app, "GET", "/api/patient/ordonnances", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn trop_de_mots_de_passe_faux_bloque_la_connexion() {
    let app = app();
    let corps = json!({ "identifiant": "cleroy", "motDePasse": "mauvais" });
    for _ in 0..5 {
        let (status, _, _) = envoyer(&app, "POST", "/api/patient/connexion", None, Some(corps.clone())).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let bon = json!({ "identifiant": "cleroy", "motDePasse": MDP_PATIENT_DEMO });
    let (status, entetes, _) = envoyer(&app, "POST", "/api/patient/connexion", None, Some(bon)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert!(entetes.contains_key(header::RETRY_AFTER));
}
