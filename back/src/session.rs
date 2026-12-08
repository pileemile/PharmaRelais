//! Sessions : le cookie SESSION désigne une personne connectée de l'officine,
//! le cookie SESSION_PATIENT une patiente connectée à son espace MediSlot (écran 2).
//! Deux magasins distincts : une session patiente n'ouvre jamais une route du comptoir, et l'inverse.
//!
//! - jeton de 256 bits tiré au hasard à chaque connexion (pas de fixation de session) ;
//! - cookie HttpOnly (illisible par le JavaScript), SameSite=Strict (pas envoyé depuis un autre
//!   site), Path=/api (pas envoyé ailleurs), Secure (HTTPS ; localhost est accepté par les navigateurs) ;
//! - fin de session après 30 minutes sans activité : un poste resté ouvert se referme seul.
//!
//! Le rôle vient de la session côté serveur, jamais de la requête.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{FromRef, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::header::COOKIE;
use axum::http::request::Parts;

use crate::modele::Role;
use crate::probleme::Probleme;

pub const NOM_COOKIE: &str = "SESSION";
pub const NOM_COOKIE_PATIENT: &str = "SESSION_PATIENT";
pub const INACTIVITE_MAX: Duration = Duration::from_secs(30 * 60);

#[derive(Debug, Clone)]
pub struct Utilisateur {
    pub nom: String,
    pub role: Role,
    pub pharmacie: String,
    /// Numéro RPPS, transmis à MediSlot pour nommer le pharmacien qui valide.
    pub rpps: String,
}

#[derive(Debug)]
struct Ouverte<U> {
    utilisateur: U,
    derniere_activite: Instant,
    /// Jetons fixes de test (`SESSION=essai`) : n'expirent pas.
    permanente: bool,
}

/// Patiente connectée à son espace MediSlot : elle ne voit que ses ordonnances.
#[derive(Debug, Clone)]
pub struct Patiente {
    /// Identifiant de connexion, qui relie la patiente à ses ordonnances chez MediSlot.
    pub compte: String,
    pub nom: String,
}

#[derive(Debug, Clone)]
pub struct Sessions<U = Utilisateur> {
    ouvertes: Arc<Mutex<HashMap<String, Ouverte<U>>>>,
    nom_cookie: &'static str,
    /// Le navigateur n'envoie le cookie qu'aux adresses sous ce chemin.
    chemin: &'static str,
    /// Attribut Secure du cookie (désactivable pour un accès HTTP hors localhost).
    pub cookie_secure: bool,
}

/// Sessions du comptoir : cookie SESSION, envoyé sous /api.
impl Default for Sessions<Utilisateur> {
    fn default() -> Self {
        Self { ouvertes: Arc::default(), nom_cookie: NOM_COOKIE, chemin: "/api", cookie_secure: true }
    }
}

impl Sessions<Patiente> {
    /// Sessions des patientes : cookie SESSION_PATIENT, envoyé sous /api/patient seulement.
    pub fn patientes() -> Self {
        Self { ouvertes: Arc::default(), nom_cookie: NOM_COOKIE_PATIENT, chemin: "/api/patient", cookie_secure: true }
    }
}

impl Sessions<Utilisateur> {
    /// Ajoute les jetons fixes `essai` (pharmacien) et `preparateur`, pour les `curl` de l'énoncé,
    /// les scans et les tests. À ne pas activer en production : c'est une porte d'entrée sans mot de passe.
    pub fn avec_jetons_de_test(self) -> Self {
        let pharmacie = "Pharmacie Bellevue".to_string();
        let fixes = [
            ("essai", "Nadia Benali", Role::Pharmacien, "10000000001"),
            ("preparateur", "Léo Garcia", Role::Preparateur, "10000000003"),
        ];
        {
            let mut ouvertes = self.ouvertes.lock().expect("verrou sessions");
            for (jeton, nom, role, rpps) in fixes {
                ouvertes.insert(
                    jeton.into(),
                    Ouverte {
                        utilisateur: Utilisateur { nom: nom.into(), role, pharmacie: pharmacie.clone(), rpps: rpps.into() },
                        derniere_activite: Instant::now(),
                        permanente: true,
                    },
                );
            }
        }
        self
    }
}

impl<U: Clone> Sessions<U> {
    pub fn nom_cookie(&self) -> &'static str {
        self.nom_cookie
    }

    /// Ouvre une session et renvoie son jeton.
    pub fn ouvrir(&self, utilisateur: U) -> String {
        let mut octets = [0u8; 32];
        getrandom::fill(&mut octets).expect("générateur aléatoire du système");
        let jeton = hex::encode(octets);
        let mut ouvertes = self.ouvertes.lock().expect("verrou sessions");
        // Ménage des sessions expirées à chaque connexion.
        ouvertes.retain(|_, o| o.permanente || o.derniere_activite.elapsed() < INACTIVITE_MAX);
        ouvertes.insert(jeton.clone(), Ouverte { utilisateur, derniere_activite: Instant::now(), permanente: false });
        jeton
    }

    pub fn fermer(&self, jeton: &str) {
        self.ouvertes.lock().expect("verrou sessions").remove(jeton);
    }

    /// L'utilisateur de la session, si elle existe et n'a pas expiré ; repousse l'expiration.
    fn trouver(&self, jeton: &str) -> Option<U> {
        let mut ouvertes = self.ouvertes.lock().expect("verrou sessions");
        let ouverte = ouvertes.get_mut(jeton)?;
        if !ouverte.permanente && ouverte.derniere_activite.elapsed() >= INACTIVITE_MAX {
            ouvertes.remove(jeton);
            return None;
        }
        ouverte.derniere_activite = Instant::now();
        Some(ouverte.utilisateur.clone())
    }

    /// En-tête Set-Cookie qui pose le jeton.
    pub fn cookie(&self, jeton: &str) -> String {
        format!(
            "{}={jeton}; HttpOnly; SameSite=Strict; Path={}; Max-Age={}{}",
            self.nom_cookie,
            self.chemin,
            INACTIVITE_MAX.as_secs(),
            if self.cookie_secure { "; Secure" } else { "" }
        )
    }

    /// En-tête Set-Cookie qui efface le jeton côté navigateur.
    pub fn cookie_efface(&self) -> String {
        format!(
            "{}=; HttpOnly; SameSite=Strict; Path={}; Max-Age=0{}",
            self.nom_cookie,
            self.chemin,
            if self.cookie_secure { "; Secure" } else { "" }
        )
    }
}

/// Valeur du cookie `nom` dans les en-têtes de la requête.
pub fn jeton_du_cookie(entetes: &HeaderMap, nom: &str) -> Option<String> {
    entetes
        .get_all(COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|paire| paire.trim().split_once('='))
        .find(|(n, _)| *n == nom)
        .map(|(_, valeur)| valeur.to_string())
}

/// Personne connectée, extraite du cookie SESSION. Sans session valide : 401 (F8).
#[derive(Debug, Clone)]
pub struct Connecte {
    pub jeton: String,
    pub utilisateur: Utilisateur,
}

impl<S> FromRequestParts<S> for Connecte
where
    Sessions<Utilisateur>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Probleme;

    async fn from_request_parts(parts: &mut Parts, etat: &S) -> Result<Self, Self::Rejection> {
        let sessions = Sessions::<Utilisateur>::from_ref(etat);
        let jeton = jeton_du_cookie(&parts.headers, sessions.nom_cookie).ok_or_else(Probleme::session)?;
        let utilisateur = sessions.trouver(&jeton).ok_or_else(Probleme::session)?;
        Ok(Self { jeton, utilisateur })
    }
}

/// Patiente connectée, extraite du cookie SESSION_PATIENT. Sans session valide : 401.
/// Le cookie SESSION du comptoir n'est jamais lu ici.
#[derive(Debug, Clone)]
pub struct PatienteConnectee {
    pub jeton: String,
    pub patiente: Patiente,
}

impl<S> FromRequestParts<S> for PatienteConnectee
where
    Sessions<Patiente>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Probleme;

    async fn from_request_parts(parts: &mut Parts, etat: &S) -> Result<Self, Self::Rejection> {
        let sessions = Sessions::<Patiente>::from_ref(etat);
        let jeton = jeton_du_cookie(&parts.headers, sessions.nom_cookie).ok_or_else(Probleme::session)?;
        let patiente = sessions.trouver(&jeton).ok_or_else(Probleme::session)?;
        Ok(Self { jeton, patiente })
    }
}

/// Jeton éventuel du comptoir (cookie SESSION), sans exiger de session valide (déconnexion).
pub struct JetonEventuel(pub Option<String>);

impl<S: Send + Sync> FromRequestParts<S> for JetonEventuel {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(jeton_du_cookie(&parts.headers, NOM_COOKIE)))
    }
}
