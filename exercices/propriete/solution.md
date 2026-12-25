`mut lettre` dans les parenthèses veut dire : la fonction possède la lettre et compte la modifier. Personne d'autre ne la tient, c'est donc sans danger.

Dans `avec_double`, l'ordre compte. On fait la copie pendant qu'on a encore l'original, puis on rend les deux. Écrire `(lettre, lettre.clone())` serait refusé : la lettre serait déjà partie au moment de la copier.
