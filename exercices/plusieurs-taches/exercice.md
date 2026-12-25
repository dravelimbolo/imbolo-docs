### Exercice : compter à plusieurs

`somme` additionne une liste en la partageant entre plusieurs fils.

1. Coupez la liste en au plus `fils` morceaux avec `chunks`. La taille d'un morceau s'obtient avec `nombres.len().div_ceil(fils)`, qui arrondit vers le haut.
2. `chunks(0)` arrête le programme : pensez à la liste vide.
3. Additionnez chaque morceau dans son propre fil, puis réunissez les réponses.

`fils` est toujours supérieur à zéro.
