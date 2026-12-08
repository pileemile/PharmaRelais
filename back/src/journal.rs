//! Journal des actions du comptoir (audit) : qui a fait quoi, sur quelle ordonnance, quand.
//! Ni code, ni donnée de santé dans le journal.

use std::sync::{Arc, Mutex};

use chrono::{DateTime, FixedOffset};
use uuid::Uuid;

use crate::Horloge;
use crate::session::Connecte;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evenement {
    Connexion,
    Recherche { ordonnance: Uuid },
    Delivrance { ordonnance: Uuid, numero: u32 },
    DemandeValidation { ordonnance: Uuid },
}

#[derive(Debug, Clone)]
pub struct Entree {
    pub quand: DateTime<FixedOffset>,
    pub qui: String,
    pub pharmacie: String,
    pub evenement: Evenement,
}

#[derive(Clone)]
pub struct Journal {
    entrees: Arc<Mutex<Vec<Entree>>>,
    horloge: Horloge,
}

impl Journal {
    pub fn new(horloge: Horloge) -> Self {
        Self { entrees: Arc::default(), horloge }
    }

    pub fn noter(&self, connecte: &Connecte, evenement: Evenement) {
        let entree = Entree {
            quand: (self.horloge)(),
            qui: connecte.utilisateur.nom.clone(),
            pharmacie: connecte.utilisateur.pharmacie.clone(),
            evenement,
        };
        tracing::info!(qui = %entree.qui, pharmacie = %entree.pharmacie, evenement = ?entree.evenement, "journal");
        self.entrees.lock().expect("verrou journal").push(entree);
    }

    pub fn entrees(&self) -> Vec<Entree> {
        self.entrees.lock().expect("verrou journal").clone()
    }
}
