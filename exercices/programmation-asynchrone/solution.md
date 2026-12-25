`join!` rend un groupe de deux valeurs, exactement la réponse attendue. Écrire `(meteo.await, train.await)` donnerait les mêmes valeurs en cinq secondes au lieu de trois : le test compare la durée pour cette raison.

`timeout` rend un `Result`. `.ok()` transforme l'erreur en `None`, car ici la raison du retard ne nous intéresse pas.
