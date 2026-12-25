use tokio::time::Duration;

/// Attente maximale d'une réponse.
pub const LIMITE: Duration = Duration::from_secs(2);

/// Attend les deux réponses en même temps.
pub async fn les_deux(
    meteo: impl Future<Output = String>,
    train: impl Future<Output = String>,
) -> (String, String) {
    // Juste, mais trop lent : le train n'avance pas pendant la météo.
    (meteo.await, train.await)
}

/// Attend une réponse au plus pendant `LIMITE`.
pub async fn avec_limite(reponse: impl Future<Output = String>) -> Option<String> {
    // Aucune limite pour l'instant : une réponse absente bloque tout.
    Some(reponse.await)
}
