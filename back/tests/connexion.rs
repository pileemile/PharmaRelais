//! Connexion / déconnexion : cookie, mots de passe, limite d'essais, expiration du jeton.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use http_body_util::BodyExt;
use pharmarelais_back::comptes::Comptes;
use pharmarelais_back::medislot::memoire::{MediSlotMemoire, jeu_de_demo};
use pharmarelais_back::session::Sessions;
use pharmarelais_back::{Etat, application, horloge_systeme};
use serde_json::{Value, json};
use tower::ServiceExt;

const MDP_PHARMACIEN: &str = "Bellevue-Pharmacien-2026";

fn app() -> Router {
    let horloge = horloge_systeme();
    let medislot = MediSlotMemoire::new(jeu_de_demo(), horloge.clone());
    // Sans jetons de test : seule la connexion ouvre une session.
    application(Arc::new(Etat::new(medislot, Comptes::demo(), Sessions::default(), horloge)))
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

async fn connecter(app: &Router, identifiant: &str, mdp: &str) -> (StatusCode, HeaderMap, Value) {
    let corps = json!({ "identifiant": identifiant, "motDePasse": mdp });
    envoyer(app, "POST", "/api/comptoir/connexion", None, Some(corps)).await
}

/// "SESSION=<jeton>" extrait du Set-Cookie.
fn cookie_de(entetes: &HeaderMap) -> String {
    entetes[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_string()
}

#[tokio::test]
async fn connexion_pose_un_cookie_sur_et_ouvre_la_session() {
    let app = app();
    let (status, entetes, corps) = connecter(&app, "nbenali", MDP_PHARMACIEN).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(corps, json!({"nom":"Nadia Benali","role":"PHARMACIEN","pharmacie":"Pharmacie Bellevue"}));

    let set_cookie = entetes[header::SET_COOKIE].to_str().unwrap();
    for attribut in ["HttpOnly", "SameSite=Strict", "Path=/api", "Secure", "Max-Age=1800"] {
        assert!(set_cookie.contains(attribut), "{attribut} manquant dans {set_cookie}");
    }
    let cookie = cookie_de(&entetes);
    assert_eq!(cookie.len(), "SESSION=".len() + 64, "jeton de 256 bits en hexadécimal");

    let (status, _, moi) = envoyer(&app, "GET", "/api/comptoir/moi", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(moi["role"], "PHARMACIEN");
}

#[tokio::test]
async fn le_preparateur_a_son_role() {
    let app = app();
    let (_, entetes, corps) = connecter(&app, "lgarcia", "Bellevue-Preparateur-2026").await;
    assert_eq!(corps["role"], "PREPARATEUR");
    let cookie = cookie_de(&entetes);
    let uri = "/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance";
    let (status, _, _) = envoyer(&app, "POST", uri, Some(&cookie), Some(json!({"code":"K7QM3XWP9TDA"}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn mauvais_mot_de_passe_ou_identifiant_inconnu_meme_reponse() {
    let app = app();
    let (s1, e1, c1) = connecter(&app, "nbenali", "mauvais").await;
    let (s2, _, c2) = connecter(&app, "inconnu", MDP_PHARMACIEN).await;
    assert_eq!(s1, StatusCode::UNAUTHORIZED);
    assert_eq!(c1, c2, "ne pas dire si l'identifiant existe");
    assert_eq!(s1, s2);
    assert_eq!(c1["type"], "/erreurs/identifiants");
    assert!(e1.get(header::SET_COOKIE).is_none());
}

#[tokio::test]
async fn corps_invalides() {
    let app = app();
    for corps in [
        json!({"identifiant":"nbenali","motDePasse":MDP_PHARMACIEN,"role":"PHARMACIEN"}),
        json!({"identifiant":"nbenali"}),
        json!({"identifiant":"","motDePasse":"x"}),
    ] {
        let (status, _, c) = envoyer(&app, "POST", "/api/comptoir/connexion", None, Some(corps)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(c["type"], "/erreurs/invalide");
    }
    // Sans Content-Type JSON (ex. formulaire d'un autre site) : refusé.
    let req = Request::post("/api/comptoir/connexion")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("identifiant=nbenali&motDePasse=x"))
        .unwrap();
    assert_eq!(app.clone().oneshot(req).await.unwrap().status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn cinq_mots_de_passe_faux_bloquent_l_identifiant() {
    let app = app();
    for _ in 0..5 {
        assert_eq!(connecter(&app, "nbenali", "mauvais").await.0, StatusCode::UNAUTHORIZED);
    }
    // Même le bon mot de passe attend.
    let (status, entetes, corps) = connecter(&app, "nbenali", MDP_PHARMACIEN).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert!(entetes.contains_key(header::RETRY_AFTER));
    assert_eq!(corps["title"], "Trop d'essais de connexion. Réessayez dans une minute.");
    // Un autre compte n'est pas bloqué.
    assert_eq!(connecter(&app, "lgarcia", "Bellevue-Preparateur-2026").await.0, StatusCode::OK);
}

#[tokio::test]
async fn deconnexion_invalide_le_jeton() {
    let app = app();
    let (_, entetes, _) = connecter(&app, "nbenali", MDP_PHARMACIEN).await;
    let cookie = cookie_de(&entetes);

    let (status, entetes, _) = envoyer(&app, "POST", "/api/comptoir/deconnexion", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(entetes[header::SET_COOKIE].to_str().unwrap().contains("Max-Age=0"));

    // Rejouer l'ancien cookie ne marche plus.
    let (status, _, _) = envoyer(&app, "GET", "/api/comptoir/moi", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // Se déconnecter sans session n'est pas une erreur.
    let (status, _, _) = envoyer(&app, "POST", "/api/comptoir/deconnexion", None, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn nouvelle_connexion_nouveau_jeton_et_ancien_ferme() {
    let app = app();
    let (_, e1, _) = connecter(&app, "nbenali", MDP_PHARMACIEN).await;
    let ancien = cookie_de(&e1);
    // Reconnexion depuis le même navigateur (l'ancien cookie est envoyé).
    let req = Request::post("/api/comptoir/connexion")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &ancien)
        .body(Body::from(json!({"identifiant":"lgarcia","motDePasse":"Bellevue-Preparateur-2026"}).to_string()))
        .unwrap();
    let rep = app.clone().oneshot(req).await.unwrap();
    let nouveau = cookie_de(rep.headers());
    assert_ne!(ancien, nouveau);
    assert_eq!(envoyer(&app, "GET", "/api/comptoir/moi", Some(&ancien), None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(envoyer(&app, "GET", "/api/comptoir/moi", Some(&nouveau), None).await.2["role"], "PREPARATEUR");
}

#[tokio::test]
async fn sans_jetons_de_test_session_essai_refusee() {
    let (status, _, _) = envoyer(&app(), "GET", "/api/comptoir/moi", Some("SESSION=essai"), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
