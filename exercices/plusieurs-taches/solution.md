`.max(1)` règle le cas de la liste vide : la taille n'est jamais nulle, et il n'y a alors aucun morceau.

Les poignées sont rangées dans une liste **avant** d'attendre. Appeler `join` juste après `spawn` ferait travailler une seule personne à la fois : le résultat serait juste, mais on n'aurait rien gagné.

Si un fil panique, `resume_unwind` transmet la panique au lieu de rendre une somme fausse.
