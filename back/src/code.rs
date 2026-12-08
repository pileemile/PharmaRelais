//! Lecture du corps `{"code": "..."}` : champ unique, 12 caractères `^[A-HJ-NP-Z2-9]{12}$` (F3, F4).

use crate::modele::CodeOrdonnance;
use crate::probleme::Probleme;

pub const LONGUEUR: usize = 12;

/// Alphabet sans signes ambigus : ni 0 ni O, ni 1 ni I.
pub fn est_valide(code: &str) -> bool {
    code.len() == LONGUEUR
        && code.bytes().all(|c| matches!(c, b'A'..=b'H' | b'J'..=b'N' | b'P'..=b'Z' | b'2'..=b'9'))
}

/// Désérialise et valide le corps. Toute erreur donne le même 400, sans écho de la saisie.
pub fn lire(corps: &[u8]) -> Result<String, Probleme> {
    let CodeOrdonnance { code } = serde_json::from_slice(corps).map_err(|_| Probleme::invalide())?;
    if est_valide(&code) { Ok(code) } else { Err(Probleme::invalide()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepte_un_code_bien_forme() {
        assert_eq!(lire(br#"{"code":"K7QM3XWP9TDA"}"#), Ok("K7QM3XWP9TDA".into()));
    }

    #[test]
    fn refuse_les_codes_mal_formes() {
        for code in ["4821", "K7QM3XWP9TD0", "K7QM3XWP9TDI", "k7qm3xwp9tda", "K7QM 3XWP 9TDA", "K7QM3XWP9TDAB"] {
            assert!(!est_valide(code), "{code} devrait être refusé");
        }
    }

    #[test]
    fn refuse_un_champ_en_trop_ou_manquant() {
        assert!(lire(br#"{"code":"K7QM3XWP9TDA","status":"DELIVREE"}"#).is_err());
        assert!(lire(br#"{}"#).is_err());
        assert!(lire(b"pas du json").is_err());
        assert!(lire(br#"{"code":4821}"#).is_err());
    }
}
