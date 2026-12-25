`map_err` donne notre nom à l'erreur de `parse`, puis `?` la transmet. Après ces deux lignes, on est certain d'avoir deux nombres.

Le test `billet < total` vient avant la soustraction. Quand on arrive à la dernière ligne, le calcul ne peut plus descendre sous zéro.

`PartialEq`, dans `derive`, permet aux tests de comparer deux réponses avec `==`.
