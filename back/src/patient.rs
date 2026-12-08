//! Espace patient MediSlot (écran 2), simulé par ce back pour la démonstration.
//!
//! POST /api/patient/connexion   {"identifiant", "motDePasse"} -> 200 {"nom"} + cookie SESSION_PATIENT
//! POST /api/patient/deconnexion                               -> 204 + cookie effacé
//! GET  /api/patient/ordonnances                               -> les ordonnances de la patiente connectée
//!
//! Corrige les défauts de la maquette : pas d'identifiant dans l'adresse (`/mes-ordonnances/3187`),
//! connexion obligatoire, la patiente ne voit que ses ordonnances, code de 12 caractères.
//! Le code (et donc le QR code) n'est renvoyé que tant qu'il peut servir.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::Etat;
use crate::connexion::{Identifiants, authentifier};
use crate::medislot::EspacePatient;
use crate::modele::OrdonnancePatient;
use crate::probleme::Probleme;
use crate::session::{PatienteConnectee, jeton_du_cookie};

#[derive(Debug, Serialize)]
pub struct MoiPatiente {
    pub nom: String,
}

pub async fn connexion<M: EspacePatient>(
    State(etat): State<Arc<Etat<M>>>,
    entetes: HeaderMap,
    corps: Result<Json<Identifiants>, JsonRejection>,
) -> Result<Response, Probleme> {
    let patiente = authentifier(&etat.limiteur, &etat.comptes_patientes, "patient", corps).await?;
    let sessions = &etat.sessions_patientes;
    // Nouveau jeton à chaque connexion ; l'ancien éventuel est fermé.
    if let Some(ancien) = jeton_du_cookie(&entetes, sessions.nom_cookie()) {
        sessions.fermer(&ancien);
    }
    let moi = MoiPatiente { nom: patiente.nom.clone() };
    let jeton = sessions.ouvrir(patiente);
    Ok(([(SET_COOKIE, sessions.cookie(&jeton))], Json(moi)).into_response())
}

/// Toujours 204, session ouverte ou non.
pub async fn deconnexion<M: EspacePatient>(State(etat): State<Arc<Etat<M>>>, entetes: HeaderMap) -> Response {
    let sessions = &etat.sessions_patientes;
    if let Some(jeton) = jeton_du_cookie(&entetes, sessions.nom_cookie()) {
        sessions.fermer(&jeton);
    }
    (StatusCode::NO_CONTENT, [(SET_COOKIE, sessions.cookie_efface())]).into_response()
}

/// Les ordonnances de la patiente connectée seulement : le compte vient de la session, jamais de la requête.
pub async fn ordonnances<M: EspacePatient>(
    State(etat): State<Arc<Etat<M>>>,
    connectee: PatienteConnectee,
) -> Json<Vec<OrdonnancePatient>> {
    Json(etat.medislot.ordonnances_du_patient(&connectee.patiente.compte).await)
}
