### Exercice : la page de voyage

Une page affiche la météo et le prix du train. Chaque service met du temps à répondre. Les deux fonctions marchent déjà, mais elles attendent mal.

1. `les_deux` attend la météo, puis le train. Faites avancer les deux en même temps.
2. `avec_limite` attend une réponse sans fin. Donnez-lui la durée `LIMITE` : passé ce délai, elle rend `None`.

Les paramètres sont des promesses : `impl Future<Output = String>` veut dire « quelque chose qui rendra un `String` quand on l'attendra ».

Les tests emploient une horloge simulée : une minute y passe en un instant.
