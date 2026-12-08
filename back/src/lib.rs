//! Back PharmaRelais (BFF du comptoir).
//!
//! Le front du comptoir n'appelle que ce back (`/api/comptoir/*`, contrat
//! `pharmarelais-comptoir.openapi.json`). Seul ce back parle à MediSlot.

pub mod code;
pub mod comptes;
pub mod comptoir;
pub mod connexion;
pub mod journal;
pub mod limite;
pub mod medislot;
pub mod modele;
pub mod patient;
pub mod probleme;
pub mod session;

use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::http::{HeaderValue, header};
use axum::response::Response;
use axum::routing::{get, post};
use chrono::{DateTime, FixedOffset, Local, NaiveDate};

use comptes::Comptes;
use journal::Journal;
use limite::Limiteur;
use medislot::{EspacePatient, MediSlot};
use probleme::Probleme;
use session::{Patiente, Sessions};

/// Source de l'heure, remplaçable dans les tests.
pub type Horloge = Arc<dyn Fn() -> DateTime<FixedOffset> + Send + Sync>;

pub fn horloge_systeme() -> Horloge {
    Arc::new(|| Local::now().fixed_offset())
}

pub struct Etat<M> {
    pub medislot: M,
    pub comptes: Comptes,
    pub sessions: Sessions,
    /// Espace patient MediSlot (écran 2) : comptes et sessions séparés de ceux du comptoir.
    /// Vides par défaut : `main` charge les patientes de démonstration.
    pub comptes_patientes: Comptes<Patiente>,
    pub sessions_patientes: Sessions<Patiente>,
    pub limiteur: Limiteur,
    pub journal: Journal,
    pub horloge: Horloge,
}

impl<M> Etat<M> {
    pub fn new(medislot: M, comptes: Comptes, sessions: Sessions, horloge: Horloge) -> Self {
        Self {
            medislot,
            comptes,
            sessions,
            comptes_patientes: Comptes::default(),
            sessions_patientes: Sessions::patientes(),
            limiteur: Limiteur::default(),
            journal: Journal::new(horloge.clone()),
            horloge,
        }
    }

    pub fn aujourdhui(&self) -> NaiveDate {
        (self.horloge)().date_naive()
    }
}

impl<M> FromRef<Arc<Etat<M>>> for Sessions {
    fn from_ref(etat: &Arc<Etat<M>>) -> Self {
        etat.sessions.clone()
    }
}

impl<M> FromRef<Arc<Etat<M>>> for Sessions<Patiente> {
    fn from_ref(etat: &Arc<Etat<M>>) -> Self {
        etat.sessions_patientes.clone()
    }
}

pub fn application<M: MediSlot + EspacePatient>(etat: Arc<Etat<M>>) -> Router {
    Router::new()
        .route("/api/comptoir/connexion", post(connexion::connexion::<M>))
        .route("/api/comptoir/deconnexion", post(connexion::deconnexion::<M>))
        .route("/api/comptoir/moi", get(comptoir::moi))
        .route("/api/comptoir/recherche", post(comptoir::recherche::<M>))
        .route("/api/comptoir/ordonnances/{id}/delivrance", post(comptoir::delivrance::<M>))
        .route("/api/comptoir/ordonnances/{id}/demande-validation", post(comptoir::demande_validation::<M>))
        .route("/api/patient/connexion", post(patient::connexion::<M>))
        .route("/api/patient/deconnexion", post(patient::deconnexion::<M>))
        .route("/api/patient/ordonnances", get(patient::ordonnances::<M>))
        .fallback(|| async { Probleme::route_inconnue() })
        .method_not_allowed_fallback(|| async { Probleme::methode() })
        .layer(axum::middleware::map_response(entetes_securite))
        .with_state(etat)
}

/// Données de santé : jamais en cache, jamais interprétées autrement que comme du JSON,
/// jamais chargées par une autre origine. Pas d'en-tête CORS : le front passe par la même origine.
async fn entetes_securite(mut reponse: Response) -> Response {
    let h = reponse.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert("cross-origin-resource-policy", HeaderValue::from_static("same-origin"));
    reponse
}
