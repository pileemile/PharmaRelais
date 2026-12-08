//! Ce que le back PharmaRelais attend de l'API partenaire MediSlot (étape 5).
//!
//! L'implémentation fournie (`memoire`) simule MediSlot en mémoire. Un vrai client HTTP
//! (jeton OAuth 2 client credentials, en-tête Idempotency-Key) implémentera le même trait :
//! le reste du back n'a pas à changer.

pub mod memoire;

use std::future::Future;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::modele::{OrdonnanceComptoir, ResultatDelivrance};
use crate::probleme::Probleme;

/// Refus renvoyés par MediSlot, relayés tels quels au comptoir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusMediSlot {
    Introuvable,
    DejaDelivree,
    TropTot(NaiveDate),
    Expiree,
    Annulee,
    Indisponible,
}

impl From<RefusMediSlot> for Probleme {
    fn from(refus: RefusMediSlot) -> Self {
        match refus {
            RefusMediSlot::Introuvable => Probleme::introuvable(),
            RefusMediSlot::DejaDelivree => Probleme::deja_delivree(),
            RefusMediSlot::TropTot(date) => Probleme::trop_tot(date),
            RefusMediSlot::Expiree => Probleme::expiree(),
            RefusMediSlot::Annulee => Probleme::annulee(),
            RefusMediSlot::Indisponible => Probleme::indisponible(),
        }
    }
}

pub trait MediSlot: Send + Sync + 'static {
    /// POST /partner/prescriptions/lookup (scope prescriptions:read).
    fn rechercher(&self, code: &str) -> impl Future<Output = Result<OrdonnanceComptoir, RefusMediSlot>> + Send;

    /// POST /partner/prescriptions/{id}/dispense (scope prescriptions:dispense).
    /// Deux appels avec la même clé d'idempotence n'enregistrent qu'une délivrance.
    fn delivrer(
        &self,
        id: Uuid,
        code: &str,
        pharmacien_rpps: &str,
        cle_idempotence: Uuid,
    ) -> impl Future<Output = Result<ResultatDelivrance, RefusMediSlot>> + Send;
}
