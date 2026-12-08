//! Comptes de l'officine (et des patientes de l'espace MediSlot) : identifiant + mot de passe haché (Argon2id).
//!
//! Les mots de passe ne sont jamais gardés en clair : seule l'empreinte PHC est en mémoire.
//! Les comptes de démonstration sont fictifs ; en vrai, ils viendraient d'une base ou d'un annuaire.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use argon2::{Argon2, PasswordHasher, PasswordVerifier};

use crate::modele::Role;
use crate::session::{Patiente, Utilisateur};

struct Compte<U> {
    empreinte: String,
    utilisateur: U,
}

pub struct Comptes<U = Utilisateur>(Arc<HashMap<String, Compte<U>>>);

impl<U> Clone for Comptes<U> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<U> Default for Comptes<U> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

/// Mot de passe des comptes patients de démonstration (fictifs, voir README).
pub const MDP_PATIENT_DEMO: &str = "MediSlot-Patient-2026";

/// Empreinte de référence pour un identifiant inconnu : on fait le même calcul
/// que pour un vrai compte, sans quoi le temps de réponse dirait si l'identifiant existe.
static EMPREINTE_LEURRE: LazyLock<String> = LazyLock::new(|| hacher("leurre-pour-identifiant-inconnu"));

pub fn hacher(mot_de_passe: &str) -> String {
    Argon2::default()
        .hash_password(mot_de_passe.as_bytes())
        .expect("hachage Argon2")
        .to_string()
}

impl<U: Clone> Comptes<U> {
    /// `(identifiant, mot de passe en clair, utilisateur)` : le mot de passe est haché aussitôt.
    pub fn new(comptes: impl IntoIterator<Item = (String, String, U)>) -> Self {
        Self(Arc::new(
            comptes
                .into_iter()
                .map(|(id, mdp, utilisateur)| (id, Compte { empreinte: hacher(&mdp), utilisateur }))
                .collect(),
        ))
    }

    /// L'utilisateur si l'identifiant et le mot de passe correspondent.
    pub fn verifier(&self, identifiant: &str, mot_de_passe: &str) -> Option<U> {
        let compte = self.0.get(identifiant);
        let empreinte = compte.map_or(EMPREINTE_LEURRE.as_str(), |c| c.empreinte.as_str());
        let correct = Argon2::default().verify_password(mot_de_passe.as_bytes(), empreinte).is_ok();
        match compte {
            Some(c) if correct => Some(c.utilisateur.clone()),
            _ => None,
        }
    }
}

impl Comptes<Patiente> {
    /// Patientes fictives du jeu de démonstration, une par ordonnance (voir README).
    /// L'identifiant est celui que MediSlot rattache à chaque ordonnance (`patient_compte`).
    pub fn patientes_demo() -> Self {
        let patientes = [
            ("cleroy", "Camille Leroy"),
            ("hmartin", "Hugo Martin"),
            ("amartin", "Alex Martin"),
            ("yferrand", "Yanis Ferrand"),
            ("imarchand", "Inès Marchand"),
        ];
        Self::new(patientes.map(|(compte, nom)| {
            (compte.into(), MDP_PATIENT_DEMO.into(), Patiente { compte: compte.into(), nom: nom.into() })
        }))
    }
}

impl Comptes<Utilisateur> {
    /// Comptes fictifs de la Pharmacie Bellevue (voir README).
    pub fn demo() -> Self {
        let pharmacie = "Pharmacie Bellevue".to_string();
        Self::new([
            (
                "nbenali".into(),
                "Bellevue-Pharmacien-2026".into(),
                Utilisateur {
                    nom: "Nadia Benali".into(),
                    role: Role::Pharmacien,
                    pharmacie: pharmacie.clone(),
                    rpps: "10000000001".into(),
                },
            ),
            (
                "lgarcia".into(),
                "Bellevue-Preparateur-2026".into(),
                Utilisateur {
                    nom: "Léo Garcia".into(),
                    role: Role::Preparateur,
                    pharmacie,
                    rpps: "10000000003".into(),
                },
            ),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifie_le_mot_de_passe() {
        let comptes = Comptes::demo();
        assert_eq!(comptes.verifier("nbenali", "Bellevue-Pharmacien-2026").map(|u| u.role), Some(Role::Pharmacien));
        assert!(comptes.verifier("nbenali", "mauvais").is_none());
        assert!(comptes.verifier("inconnu", "Bellevue-Pharmacien-2026").is_none());
    }

    #[test]
    fn ne_garde_pas_le_mot_de_passe_en_clair() {
        let empreinte = hacher("Bellevue-Pharmacien-2026");
        assert!(empreinte.starts_with("$argon2id$"));
        assert!(!empreinte.contains("Bellevue"));
        assert_ne!(empreinte, hacher("Bellevue-Pharmacien-2026"), "sel aléatoire");
    }
}
