//! Erreurs au format problem+json (RFC 9457), avec les titres exacts du contrat.

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Probleme {
    #[serde(rename = "type")]
    pub type_: &'static str,
    pub title: &'static str,
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// En-tête Retry-After (429 seulement), jamais dans le corps.
    #[serde(skip)]
    pub retry_after: Option<u64>,
}

impl Probleme {
    const fn nouveau(status: u16, type_: &'static str, title: &'static str) -> Self {
        Self { type_, title, status, detail: None, retry_after: None }
    }

    pub fn invalide() -> Self {
        Self::nouveau(400, "/erreurs/invalide", "Demande invalide")
    }

    pub fn session() -> Self {
        Self::nouveau(401, "/erreurs/session", "Reconnectez-vous")
    }

    pub fn identifiants() -> Self {
        Self::nouveau(401, "/erreurs/identifiants", "Identifiant ou mot de passe incorrect.")
    }

    pub fn role() -> Self {
        Self::nouveau(403, "/erreurs/role", "Seul un pharmacien peut valider la délivrance.")
    }

    pub fn introuvable() -> Self {
        Self::nouveau(404, "/erreurs/introuvable", "Aucune ordonnance ne correspond à ce code.")
    }

    pub fn route_inconnue() -> Self {
        Self::nouveau(404, "/erreurs/route-inconnue", "Cette adresse n'existe pas.")
    }

    pub fn methode() -> Self {
        Self::nouveau(405, "/erreurs/methode", "Méthode non autorisée sur cette adresse.")
    }

    /// Ne dit ni où ni quand l'ordonnance a été délivrée.
    pub fn deja_delivree() -> Self {
        Self::nouveau(409, "/erreurs/deja-delivree", "Cette ordonnance a déjà été délivrée.")
    }

    pub fn trop_tot(prochaine: chrono::NaiveDate) -> Self {
        Self {
            detail: Some(format!("Possible à partir du {}.", prochaine.format("%d/%m/%Y"))),
            ..Self::nouveau(409, "/erreurs/trop-tot", "Le prochain renouvellement n'est pas encore possible.")
        }
    }

    pub fn expiree() -> Self {
        Self::nouveau(410, "/erreurs/expiree", "Cette ordonnance n'est plus valable.")
    }

    /// Pas de motif médical : le pharmacien n'en a pas besoin pour refuser.
    pub fn annulee() -> Self {
        Self {
            detail: Some("Ne délivrez pas. Orientez le patient vers son médecin.".into()),
            ..Self::nouveau(410, "/erreurs/annulee", "Le prescripteur a annulé cette ordonnance.")
        }
    }

    pub fn trop_d_essais(secondes: u64) -> Self {
        Self {
            retry_after: Some(secondes.max(1)),
            ..Self::nouveau(429, "/erreurs/trop-d-essais", "Trop de codes incorrects. Réessayez dans une minute.")
        }
    }

    pub fn trop_de_connexions(secondes: u64) -> Self {
        Self {
            retry_after: Some(secondes.max(1)),
            ..Self::nouveau(429, "/erreurs/trop-d-essais", "Trop d'essais de connexion. Réessayez dans une minute.")
        }
    }

    pub fn indisponible() -> Self {
        Self::nouveau(502, "/erreurs/medislot-indisponible", "MediSlot ne répond pas. Réessayez dans un instant.")
    }
}

impl IntoResponse for Probleme {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let mut reponse = (status, serde_json::to_string(&self).unwrap_or_default()).into_response();
        let entetes = reponse.headers_mut();
        entetes.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/problem+json"));
        if let Some(secondes) = self.retry_after {
            entetes.insert(header::RETRY_AFTER, HeaderValue::from(secondes));
        }
        reponse
    }
}
