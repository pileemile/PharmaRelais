//! Schémas du contrat pharmarelais-comptoir.openapi.json, côté comptoir.
//! La réponse de recherche ne contient que ce qui sert à délivrer.

use chrono::{DateTime, FixedOffset, NaiveDate};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Pharmacien,
    Preparateur,
}

#[derive(Debug, Serialize)]
pub struct Moi {
    pub nom: String,
    pub role: Role,
    pub pharmacie: String,
}

/// Corps des POST : le code seul. Tout champ en plus est refusé (F3).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodeOrdonnance {
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Patient {
    pub nom: String,
    pub prenom: String,
    pub date_naissance: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Prescripteur {
    pub nom: String,
    pub specialite: String,
    pub rpps: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ligne {
    pub medicament: String,
    pub posologie: String,
    pub duree: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Renouvellement {
    pub total: u32,
    pub effectuees: u32,
    pub prochaine_des: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrdonnanceComptoir {
    pub id: Uuid,
    pub patient: Patient,
    pub prescripteur: Prescripteur,
    pub emise_le: NaiveDate,
    pub valable_jusqu_au: NaiveDate,
    pub lignes: Vec<Ligne>,
    pub renouvellement: Renouvellement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StatutDelivrance {
    Delivree,
    ARenouveler,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultatDelivrance {
    pub id: Uuid,
    pub statut: StatutDelivrance,
    pub numero: u32,
    pub restantes: u32,
    pub delivree_le: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prochaine_des: Option<NaiveDate>,
}

/// Où en est l'ordonnance, vu par la patiente (écran 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StatutPatient {
    ADelivrer,
    ARenouveler,
    Delivree,
    Expiree,
    Annulee,
}

impl StatutPatient {
    /// Statut final : le code ne sert plus, son QR code est détruit.
    pub fn est_final(self) -> bool {
        matches!(self, Self::Delivree | Self::Expiree | Self::Annulee)
    }
}

/// Une ordonnance dans l'espace de la patiente (écran 2). Ni téléphone, ni motif.
/// `code` (ce que contient le QR code) n'est présent que tant qu'il peut servir :
/// délivrée, expirée ou annulée, il est effacé et le QR code est détruit.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrdonnancePatient {
    pub id: Uuid,
    pub prescripteur: Prescripteur,
    pub emise_le: NaiveDate,
    pub valable_jusqu_au: NaiveDate,
    pub lignes: Vec<Ligne>,
    pub renouvellement: Renouvellement,
    pub statut: StatutPatient,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Date et heure de la dernière délivrance (sans nom de pharmacie).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivree_le: Option<DateTime<FixedOffset>>,
}
