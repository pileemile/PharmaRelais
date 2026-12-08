//! MediSlot simulé en mémoire : la « base MediSlot » du schéma d'architecture.
//!
//! - codes stockés hachés (SHA-256), jamais en clair ;
//! - un verrou unique sérialise les délivrances (pas de double délivrance simultanée) ;
//! - les clés d'idempotence déjà vues renvoient le résultat déjà enregistré ;
//! - le téléphone et le motif existent dans la base mais ne sortent jamais vers le comptoir.

use std::collections::HashMap;
use std::sync::Mutex;

use chrono::{Months, NaiveDate, Timelike};
use sha2::{Digest, Sha256};
use uuid::{Uuid, uuid};

use super::{MediSlot, RefusMediSlot};
use crate::Horloge;
use crate::modele::{
    Ligne, OrdonnanceComptoir, Patient, Prescripteur, Renouvellement, ResultatDelivrance, StatutDelivrance,
};

/// Règle du TP : une ordonnance est valable trois mois.
const VALIDITE_MOIS: u32 = 3;

#[derive(Debug, Clone)]
pub struct Enregistrement {
    pub id: Uuid,
    pub code: &'static str,
    pub patient: Patient,
    pub prescripteur: Prescripteur,
    /// Données du dossier médical : restent chez MediSlot.
    pub telephone: String,
    pub motif: String,
    pub emise_le: NaiveDate,
    pub lignes: Vec<Ligne>,
    pub total: u32,
    pub effectuees: u32,
    pub annulee: bool,
}

#[derive(Default)]
struct Base {
    ordonnances: HashMap<Uuid, Enregistrement>,
    par_code: HashMap<String, Uuid>,
    /// clé d'idempotence -> délivrance déjà enregistrée
    idempotence: HashMap<Uuid, ResultatDelivrance>,
}

pub struct MediSlotMemoire {
    base: Mutex<Base>,
    horloge: Horloge,
}

pub fn hacher(code: &str) -> String {
    hex::encode(Sha256::digest(code.as_bytes()))
}

fn mois(date: NaiveDate, n: u32) -> NaiveDate {
    date.checked_add_months(Months::new(n)).expect("date dans les bornes")
}

impl Enregistrement {
    fn valable_jusqu_au(&self) -> NaiveDate {
        mois(self.emise_le, VALIDITE_MOIS)
    }

    /// Renouvellement n°k possible à partir de emise_le + k mois ; la 1re délivrance dès l'émission.
    fn prochaine_des(&self) -> NaiveDate {
        mois(self.emise_le, self.effectuees)
    }

    /// Refus communs à la recherche et à la délivrance.
    fn verifier(&self, aujourdhui: NaiveDate) -> Result<(), RefusMediSlot> {
        if self.annulee {
            Err(RefusMediSlot::Annulee)
        } else if aujourdhui > self.valable_jusqu_au() {
            Err(RefusMediSlot::Expiree)
        } else if self.effectuees >= self.total {
            Err(RefusMediSlot::DejaDelivree)
        } else {
            Ok(())
        }
    }

    /// Réponse réduite : ni téléphone, ni motif, ni code.
    fn vers_comptoir(&self) -> OrdonnanceComptoir {
        OrdonnanceComptoir {
            id: self.id,
            patient: self.patient.clone(),
            prescripteur: self.prescripteur.clone(),
            emise_le: self.emise_le,
            valable_jusqu_au: self.valable_jusqu_au(),
            lignes: self.lignes.clone(),
            renouvellement: Renouvellement {
                total: self.total,
                effectuees: self.effectuees,
                prochaine_des: self.prochaine_des(),
            },
        }
    }
}

impl MediSlotMemoire {
    pub fn new(enregistrements: Vec<Enregistrement>, horloge: Horloge) -> Self {
        let mut base = Base::default();
        for e in enregistrements {
            base.par_code.insert(hacher(e.code), e.id);
            base.ordonnances.insert(e.id, e);
        }
        Self { base: Mutex::new(base), horloge }
    }

    fn aujourdhui(&self) -> NaiveDate {
        (self.horloge)().date_naive()
    }

    /// Le médecin annule depuis MediSlot Pro (F24) : utile pour les démonstrations et les tests.
    pub fn annuler(&self, id: Uuid) {
        if let Some(e) = self.base.lock().expect("verrou base").ordonnances.get_mut(&id) {
            e.annulee = true;
        }
    }
}

impl MediSlot for MediSlotMemoire {
    async fn rechercher(&self, code: &str) -> Result<OrdonnanceComptoir, RefusMediSlot> {
        let aujourdhui = self.aujourdhui();
        let base = self.base.lock().expect("verrou base");
        let id = base.par_code.get(&hacher(code)).ok_or(RefusMediSlot::Introuvable)?;
        let e = &base.ordonnances[id];
        e.verifier(aujourdhui)?;
        Ok(e.vers_comptoir())
    }

    async fn delivrer(
        &self,
        id: Uuid,
        code: &str,
        pharmacien_rpps: &str,
        cle_idempotence: Uuid,
    ) -> Result<ResultatDelivrance, RefusMediSlot> {
        let maintenant = (self.horloge)();
        let aujourdhui = maintenant.date_naive();
        // Verrou tenu pendant toute la délivrance : deux délivrances simultanées sont sérialisées.
        let mut base = self.base.lock().expect("verrou base");

        if let Some(deja) = base.idempotence.get(&cle_idempotence) {
            return if deja.id == id { Ok(deja.clone()) } else { Err(RefusMediSlot::Introuvable) };
        }

        // L'identifiant seul ne suffit pas : le code doit désigner la même ordonnance.
        match base.par_code.get(&hacher(code)) {
            Some(trouve) if *trouve == id => {}
            _ => return Err(RefusMediSlot::Introuvable),
        }
        let e = base.ordonnances.get_mut(&id).ok_or(RefusMediSlot::Introuvable)?;
        e.verifier(aujourdhui)?;
        if e.effectuees >= 1 && aujourdhui < e.prochaine_des() {
            return Err(RefusMediSlot::TropTot(e.prochaine_des()));
        }

        e.effectuees += 1;
        let restantes = e.total - e.effectuees;
        let resultat = ResultatDelivrance {
            id,
            statut: if restantes == 0 { StatutDelivrance::Delivree } else { StatutDelivrance::ARenouveler },
            numero: e.effectuees,
            restantes,
            delivree_le: maintenant.with_nanosecond(0).unwrap_or(maintenant),
            prochaine_des: (restantes > 0).then(|| e.prochaine_des()),
        };
        tracing::info!(ordonnance = %id, numero = resultat.numero, rpps = pharmacien_rpps, "délivrance enregistrée par MediSlot");
        base.idempotence.insert(cle_idempotence, resultat.clone());
        Ok(resultat)
    }
}

fn date(a: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, j).expect("date valide")
}

fn roche() -> Prescripteur {
    Prescripteur { nom: "Dr Julien Roche".into(), specialite: "cardiologue".into(), rpps: "10000000000".into() }
}

fn haddad() -> Prescripteur {
    Prescripteur { nom: "Dr Nora Haddad".into(), specialite: "médecin généraliste".into(), rpps: "10000000002".into() }
}

fn ligne(medicament: &str, posologie: &str, duree: &str) -> Ligne {
    Ligne { medicament: medicament.into(), posologie: posologie.into(), duree: duree.into() }
}

fn patient(nom: &str, prenom: &str, naissance: NaiveDate) -> Patient {
    Patient { nom: nom.into(), prenom: prenom.into(), date_naissance: naissance }
}

/// Jeu de données fictif, aligné sur les exemples de l'énoncé.
pub fn jeu_de_demo() -> Vec<Enregistrement> {
    let metformine = || vec![ligne("Metformine 1000 mg", "1 comprimé matin et soir", "1 mois, à renouveler 2 fois")];
    vec![
        Enregistrement {
            id: uuid!("6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40"),
            code: "K7QM3XWP9TDA",
            patient: patient("Leroy", "Camille", date(1991, 3, 14)),
            prescripteur: roche(),
            telephone: "06 00 00 00 00".into(),
            motif: "Douleurs thoraciques à l'effort".into(),
            emise_le: date(2026, 12, 8),
            lignes: vec![
                ligne("Bisoprolol 2,5 mg", "1 comprimé le matin", "30 jours"),
                ligne("Atorvastatine 10 mg", "1 comprimé le soir", "90 jours"),
            ],
            total: 1,
            effectuees: 0,
            annulee: false,
        },
        Enregistrement {
            id: uuid!("0b7e4d21-8c3a-4f6e-a1d5-7e9c2b4f6a18"),
            code: "R3NV8WQ2KMTB",
            patient: patient("Martin", "Hugo", date(1958, 6, 2)),
            prescripteur: haddad(),
            telephone: "06 00 00 00 01".into(),
            motif: "Diabète de type 2".into(),
            emise_le: date(2026, 11, 4),
            lignes: metformine(),
            total: 3,
            effectuees: 1,
            annulee: false,
        },
        Enregistrement {
            id: uuid!("5d2b7c94-1e3f-4a6b-8c9d-0e1f2a3b4c5d"),
            code: "ATTN6KQ3VWZH",
            patient: patient("Martin", "Alex", date(1972, 1, 20)),
            prescripteur: haddad(),
            telephone: "06 00 00 00 02".into(),
            motif: "Diabète de type 2".into(),
            emise_le: date(2026, 11, 4),
            lignes: metformine(),
            total: 3,
            effectuees: 2,
            annulee: false,
        },
        Enregistrement {
            id: uuid!("9a4e1c7b-2d5f-4b8a-b3e6-0c1d2e3f4a5b"),
            code: "ANNV7QX4PLDE",
            patient: patient("Ferrand", "Yanis", date(1985, 9, 11)),
            prescripteur: roche(),
            telephone: "06 00 00 00 03".into(),
            motif: "Hypertension".into(),
            emise_le: date(2026, 12, 2),
            lignes: vec![ligne("Amlodipine 5 mg", "1 comprimé le matin", "30 jours")],
            total: 1,
            effectuees: 0,
            annulee: true,
        },
        Enregistrement {
            id: uuid!("3c9d5e2a-7b1f-4e8c-9a6d-2f4b8c1e7a93"),
            code: "EXPR5TZ9HWCG",
            patient: patient("Marchand", "Inès", date(1979, 4, 27)),
            prescripteur: roche(),
            telephone: "06 00 00 00 04".into(),
            motif: "Contrôle annuel".into(),
            emise_le: date(2026, 9, 3),
            lignes: vec![ligne("Paracétamol 1 g", "1 comprimé si douleur", "7 jours")],
            total: 1,
            effectuees: 0,
            annulee: false,
        },
    ]
}
