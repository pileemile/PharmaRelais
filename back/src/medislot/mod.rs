//! Ce que le back PharmaRelais attend de l'API partenaire MediSlot (étape 5).
//!
//! L'implémentation fournie (`memoire`) simule MediSlot en mémoire. Un vrai client HTTP
//! (jeton OAuth 2 client credentials, en-tête Idempotency-Key) implémentera le même trait :
//! le reste du back n'a pas à changer.

pub mod memoire;

use std::future::Future;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::modele::{OrdonnanceComptoir, OrdonnancePatient, ResultatDelivrance};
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

/// Espace patient de MediSlot (écran 2) : la patiente voit ses ordonnances et le code de chacune.
/// Ce n'est pas l'API partenaire : le back PharmaRelais ne s'en sert pas pour le comptoir.
pub trait EspacePatient: Send + Sync + 'static {
    /// Les ordonnances rattachées à ce compte patient, les plus récentes d'abord.
    /// Le code n'est renvoyé que pour une ordonnance qui peut encore être délivrée.
    fn ordonnances_du_patient(&self, compte: &str) -> impl Future<Output = Vec<OrdonnancePatient>> + Send;
}
