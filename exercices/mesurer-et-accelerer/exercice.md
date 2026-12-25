### Exercice : trouver le doublon

`premier_doublon` rend le premier nombre que l'on a déjà vu en lisant la liste de gauche à droite, ou `None`. Dans `[3, 7, 5, 7, 3]`, c'est 7.

1. Parcourez la liste une seule fois.
2. Gardez les nombres déjà vus dans un `HashSet`. Sa méthode `insert` rend `false` si la valeur y était déjà.

Si le dernier test dure plus de quelques secondes, votre solution compare encore trop.
