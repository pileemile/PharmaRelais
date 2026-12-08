use std::sync::Arc;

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
    let etat = Arc::new(Etat::new(medislot, Sessions::demo(), horloge));

    let ecoute = tokio::net::TcpListener::bind(&adresse).await?;
    tracing::info!("back PharmaRelais sur http://{adresse}");
    axum::serve(ecoute, application(etat)).await
}
