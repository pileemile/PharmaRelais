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
