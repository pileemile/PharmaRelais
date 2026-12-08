//! Routes /api/comptoir/* : exactement celles du contrat, aucune route de liste (F7).

use std::sync::Arc;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use uuid::Uuid;

use crate::journal::Evenement;
use crate::medislot::{MediSlot, RefusMediSlot};
use crate::modele::{Moi, OrdonnanceComptoir, ResultatDelivrance, Role};
use crate::probleme::Probleme;
use crate::session::Connecte;
use crate::{Etat, code};

/// GET /api/comptoir/moi (F1).
pub async fn moi(connecte: Connecte) -> Json<Moi> {
    let u = connecte.utilisateur;
    Json(Moi { nom: u.nom, role: u.role, pharmacie: u.pharmacie })
}

/// POST /api/comptoir/recherche (F2, F3, F4).
pub async fn recherche<M: MediSlot>(
    State(etat): State<Arc<Etat<M>>>,
    connecte: Connecte,
    corps: Bytes,
) -> Result<Json<OrdonnanceComptoir>, Probleme> {
    let code = code::lire(&corps)?;
    let ordonnance = etat.essai(&connecte, etat.medislot.rechercher(&code)).await?;
    etat.journal.noter(&connecte, Evenement::Recherche { ordonnance: ordonnance.id });
    Ok(Json(ordonnance))
}

/// POST /api/comptoir/ordonnances/{id}/delivrance (F5) : pharmacien seulement (403).
pub async fn delivrance<M: MediSlot>(
    State(etat): State<Arc<Etat<M>>>,
    connecte: Connecte,
    id: Result<Path<Uuid>, axum::extract::rejection::PathRejection>,
    corps: Bytes,
) -> Result<Json<ResultatDelivrance>, Probleme> {
    let Path(id) = id.map_err(|_| Probleme::invalide())?;
    let code = code::lire(&corps)?;
    // Cacher le bouton au front n'est qu'un confort : c'est ici que le rôle est vérifié.
    if connecte.utilisateur.role != Role::Pharmacien {
        return Err(Probleme::role());
    }
    // Une clé par délivrance : si l'appel à MediSlot était rejoué (coupure réseau),
    // la même clé garantirait qu'une seule délivrance est enregistrée.
    let cle = Uuid::new_v4();
    let rpps = connecte.utilisateur.rpps.clone();
    let resultat = etat.essai(&connecte, etat.medislot.delivrer(id, &code, &rpps, cle)).await?;
    etat.journal.noter(&connecte, Evenement::Delivrance { ordonnance: id, numero: resultat.numero });
    Ok(Json(resultat))
}

/// POST /api/comptoir/ordonnances/{id}/demande-validation (F6) : 202, traité plus tard par un pharmacien.
pub async fn demande_validation<M: MediSlot>(
    State(etat): State<Arc<Etat<M>>>,
    connecte: Connecte,
    id: Result<Path<Uuid>, axum::extract::rejection::PathRejection>,
    corps: Bytes,
) -> Result<StatusCode, Probleme> {
    let Path(id) = id.map_err(|_| Probleme::invalide())?;
    let code = code::lire(&corps)?;
    // On vérifie l'état chez MediSlot (le médecin a pu annuler entre-temps) sans rien enregistrer.
    let ordonnance = etat.essai(&connecte, etat.medislot.rechercher(&code)).await?;
    if ordonnance.id != id {
        return Err(Probleme::introuvable());
    }
    let r = &ordonnance.renouvellement;
    if r.effectuees >= 1 && etat.aujourdhui() < r.prochaine_des {
        return Err(RefusMediSlot::TropTot(r.prochaine_des).into());
    }
    etat.journal.noter(&connecte, Evenement::DemandeValidation { ordonnance: id });
    Ok(StatusCode::ACCEPTED)
}

impl<M: MediSlot> Etat<M> {
    /// Passe un appel MediSlot par la limite d'essais : bloqué -> 429 ; code faux -> compte un échec.
    async fn essai<T>(
        &self,
        connecte: &Connecte,
        appel: impl Future<Output = Result<T, RefusMediSlot>>,
    ) -> Result<T, Probleme> {
        self.limiteur.verifier(&connecte.jeton).map_err(Probleme::trop_d_essais)?;
        match appel.await {
            Ok(valeur) => {
                self.limiteur.succes(&connecte.jeton);
                Ok(valeur)
            }
            Err(RefusMediSlot::Introuvable) => {
                self.limiteur.echec(&connecte.jeton);
                Err(Probleme::introuvable())
            }
            Err(refus) => Err(refus.into()),
        }
    }
}
