use std::sync::Arc;

use pharmarelais_back::comptes::Comptes;
use pharmarelais_back::medislot::memoire::{MediSlotMemoire, jeu_de_demo};
use pharmarelais_back::session::Sessions;
use pharmarelais_back::{Etat, application, horloge_systeme};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    // Même port que Prism : le proxy du front (/api -> 127.0.0.1:4010) marche sans changement.
    let adresse = std::env::var("ADRESSE").unwrap_or_else(|_| "127.0.0.1:4010".into());

    let horloge = horloge_systeme();
    let medislot = MediSlotMemoire::new(jeu_de_demo(), horloge.clone());
    let mut sessions = Sessions::default();
    // COOKIE_SECURE=0 seulement pour un accès en HTTP hors localhost (localhost est accepté en HTTP).
    sessions.cookie_secure = std::env::var("COOKIE_SECURE").map_or(true, |v| v != "0");
    // SESSIONS_DE_TEST=1 : jetons fixes SESSION=essai / SESSION=preparateur, pour les curl de
    // l'énoncé et le scan ZAP. Jamais en production : ils ouvrent une session sans mot de passe.
    if std::env::var("SESSIONS_DE_TEST").is_ok_and(|v| v == "1") {
        tracing::warn!("jetons de session de test actifs (SESSION=essai, SESSION=preparateur)");
        sessions = sessions.avec_jetons_de_test();
    }
    let mut etat = Etat::new(medislot, Comptes::demo(), sessions, horloge);
    // Espace patient MediSlot simulé (écran 2, QR code de chaque ordonnance).
    etat.comptes_patientes = Comptes::patientes_demo();
    etat.sessions_patientes.cookie_secure = etat.sessions.cookie_secure;
    let etat = Arc::new(etat);

    let ecoute = tokio::net::TcpListener::bind(&adresse).await?;
    tracing::info!("back PharmaRelais sur http://{adresse}");
    axum::serve(ecoute, application(etat)).await
}
