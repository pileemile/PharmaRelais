//! Connexion et déconnexion du comptoir.
//!
//! POST /api/comptoir/connexion   {"identifiant", "motDePasse"} -> 200 Moi + cookie SESSION
//! POST /api/comptoir/deconnexion                               -> 204 + cookie effacé

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::http::header::SET_COOKIE;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::Etat;
use crate::journal::Evenement;
use crate::medislot::MediSlot;
use crate::modele::Moi;
use crate::probleme::Probleme;
use crate::session::{Connecte, JetonEventuel};

/// Pas de `Debug` : le mot de passe ne doit jamais finir dans un journal.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Identifiants {
    identifiant: String,
    mot_de_passe: String,
}

pub async fn connexion<M: MediSlot>(
    State(etat): State<Arc<Etat<M>>>,
    JetonEventuel(ancien): JetonEventuel,
    corps: Result<Json<Identifiants>, JsonRejection>,
) -> Result<Response, Probleme> {
    // Json exige Content-Type: application/json : un formulaire d'un autre site ne peut pas
    // envoyer cette requête sans pré-vérification CORS (refusée, le back n'envoie pas de CORS).
    let Json(Identifiants { identifiant, mot_de_passe }) = corps.map_err(|_| Probleme::invalide())?;
    if identifiant.is_empty() || identifiant.len() > 64 || mot_de_passe.is_empty() || mot_de_passe.len() > 256 {
        return Err(Probleme::invalide());
    }

    // Limite par identifiant : 5 mots de passe faux -> 1 minute d'attente.
    let cle = format!("connexion:{identifiant}");
    etat.limiteur.verifier(&cle).map_err(Probleme::trop_de_connexions)?;

    // Argon2 est volontairement coûteux : calcul hors du fil asynchrone.
    let comptes = etat.comptes.clone();
    let id = identifiant.clone();
    let utilisateur = tokio::task::spawn_blocking(move || comptes.verifier(&id, &mot_de_passe))
        .await
        .map_err(|_| Probleme::indisponible())?;
    let Some(utilisateur) = utilisateur else {
        etat.limiteur.echec(&cle);
        tracing::warn!(identifiant = %identifiant, "connexion refusée");
        return Err(Probleme::identifiants());
    };
    etat.limiteur.succes(&cle);

    // Nouveau jeton à chaque connexion ; l'ancien éventuel est fermé (pas de fixation de session).
    if let Some(ancien) = ancien {
        etat.sessions.fermer(&ancien);
    }
    let jeton = etat.sessions.ouvrir(utilisateur.clone());
    let connecte = Connecte { jeton: jeton.clone(), utilisateur };
    etat.journal.noter(&connecte, Evenement::Connexion);

    let u = connecte.utilisateur;
    let moi = Moi { nom: u.nom, role: u.role, pharmacie: u.pharmacie };
    Ok(([(SET_COOKIE, etat.sessions.cookie(&jeton))], Json(moi)).into_response())
}

/// Toujours 204, session ouverte ou non : se déconnecter deux fois n'est pas une erreur.
pub async fn deconnexion<M: MediSlot>(
    State(etat): State<Arc<Etat<M>>>,
    JetonEventuel(jeton): JetonEventuel,
) -> Response {
    if let Some(jeton) = jeton {
        etat.sessions.fermer(&jeton);
    }
    (StatusCode::NO_CONTENT, [(SET_COOKIE, etat.sessions.cookie_efface())]).into_response()
}
