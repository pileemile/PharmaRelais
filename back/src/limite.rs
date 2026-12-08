//! Limite d'essais (429) : après trop de codes faux, la session est bloquée un moment.
//! Avec 12 caractères (~60 bits) et 5 essais par minute, deviner un code est hors de portée.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const ESSAIS_MAX: u32 = 5;
pub const BLOCAGE: Duration = Duration::from_secs(60);

#[derive(Debug, Default)]
struct Compteur {
    echecs: u32,
    bloque_jusqua: Option<Instant>,
}

#[derive(Debug, Clone, Default)]
pub struct Limiteur(Arc<Mutex<HashMap<String, Compteur>>>);

impl Limiteur {
    /// `Err(secondes)` si la clé est bloquée : secondes restantes pour Retry-After.
    pub fn verifier(&self, cle: &str) -> Result<(), u64> {
        let mut table = self.0.lock().expect("verrou du limiteur");
        let Some(compteur) = table.get_mut(cle) else { return Ok(()) };
        match compteur.bloque_jusqua {
            Some(fin) if fin > Instant::now() => Err((fin - Instant::now()).as_secs_f64().ceil() as u64),
            Some(_) => {
                compteur.bloque_jusqua = None;
                Ok(())
            }
            None => Ok(()),
        }
    }

    /// Un code faux de plus. Au 5e, blocage d'une minute.
    pub fn echec(&self, cle: &str) {
        let mut table = self.0.lock().expect("verrou du limiteur");
        let compteur = table.entry(cle.to_string()).or_default();
        compteur.echecs += 1;
        if compteur.echecs >= ESSAIS_MAX {
            compteur.echecs = 0;
            compteur.bloque_jusqua = Some(Instant::now() + BLOCAGE);
        }
    }

    /// Un code juste remet le compteur à zéro.
    pub fn succes(&self, cle: &str) {
        self.0.lock().expect("verrou du limiteur").remove(cle);
    }
}
