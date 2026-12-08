//! Sessions du comptoir : le cookie SESSION désigne une personne connectée de l'officine.
//! Le rôle vient de la session côté serveur, jamais de la requête.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::header::COOKIE;
use axum::http::request::Parts;

use crate::modele::Role;
use crate::probleme::Probleme;

#[derive(Debug, Clone)]
pub struct Utilisateur {
    pub nom: String,
    pub role: Role,
    pub pharmacie: String,
    /// Numéro RPPS, transmis à MediSlot pour nommer le pharmacien qui valide.
    pub rpps: String,
}

#[derive(Debug, Clone, Default)]
pub struct Sessions(Arc<HashMap<String, Utilisateur>>);

impl Sessions {
    pub fn new(sessions: HashMap<String, Utilisateur>) -> Self {
        Self(Arc::new(sessions))
    }

    /// Sessions de démonstration : `SESSION=essai` (pharmacien) et `SESSION=preparateur`.
    pub fn demo() -> Self {
        let pharmacie = "Pharmacie Bellevue".to_string();
        Self::new(HashMap::from([
            (
                "essai".into(),
                Utilisateur {
                    nom: "Nadia Benali".into(),
                    role: Role::Pharmacien,
                    pharmacie: pharmacie.clone(),
                    rpps: "10000000001".into(),
                },
            ),
            (
                "preparateur".into(),
                Utilisateur {
                    nom: "Léo Garcia".into(),
                    role: Role::Preparateur,
                    pharmacie,
                    rpps: "10000000003".into(),
                },
            ),
        ]))
    }

    fn trouver(&self, jeton: &str) -> Option<&Utilisateur> {
        self.0.get(jeton)
    }
}

/// Personne connectée, extraite du cookie SESSION. Sans session valide : 401 (F8).
#[derive(Debug, Clone)]
pub struct Connecte {
    pub jeton: String,
    pub utilisateur: Utilisateur,
}

impl<S> FromRequestParts<S> for Connecte
where
    Sessions: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Probleme;

    async fn from_request_parts(parts: &mut Parts, etat: &S) -> Result<Self, Self::Rejection> {
        let sessions = Sessions::from_ref(etat);
        let jeton = parts
            .headers
            .get_all(COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|paire| paire.trim().split_once('='))
            .find(|(nom, _)| *nom == "SESSION")
            .map(|(_, valeur)| valeur.to_string())
            .ok_or_else(Probleme::session)?;
        let utilisateur = sessions.trouver(&jeton).cloned().ok_or_else(Probleme::session)?;
        Ok(Self { jeton, utilisateur })
    }
}
