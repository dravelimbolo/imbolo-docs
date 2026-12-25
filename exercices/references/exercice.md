### Exercice : la liste de courses partagée

La liste est un seul texte, comme `pain, lait`.

1. `ajouter` reçoit la liste prêtée en écriture et y ajoute un article. Les articles sont séparés par une virgule et un espace, mais une liste vide ne commence pas par une virgule. `liste.is_empty()` répond vrai si elle est vide.
2. `est_note` reçoit la liste prêtée en lecture et dit si un article s'y trouve déjà. `liste.split(", ")` donne les articles un par un, à parcourir avec `for`.
