`to_lowercase` fabrique un nouveau `String`, que la table garde comme clé. C'est pour cela que la clé est un `String` et non un `&str`.

Dans `mot_le_plus_long`, on commence par « aucun mot ». Le premier mot compte zéro lettre à battre et gagne toujours. La comparaison stricte `>` garde le premier en cas d'égalité ; avec `>=`, ce serait le dernier.
