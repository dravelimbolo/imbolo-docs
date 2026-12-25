use tokio::time::{Duration, timeout};

/// Attente maximale d'une réponse.
pub const LIMITE: Duration = Duration::from_secs(2);

/// Attend les deux réponses en même temps.
pub async fn les_deux(
    meteo: impl Future<Output = String>,
    train: impl Future<Output = String>,
) -> (String, String) {
    tokio::join!(meteo, train)
}

/// Attend une réponse au plus pendant `LIMITE`.
pub async fn avec_limite(reponse: impl Future<Output = String>) -> Option<String> {
    timeout(LIMITE, reponse).await.ok()
}
