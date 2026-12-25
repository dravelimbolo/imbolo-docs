Le type `u32` de la réponse suffit à `sum`, et `Vec<&str>` suffit à `collect`.

Dans `le_plus_cher`, `filter` passe avant `max_by_key` : un article épuisé ne doit pas gagner. La réponse est un prêt, car la fonction a reçu un prêt : elle montre l'article sans le copier.
