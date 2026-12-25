`prix_solde` ne connaît pas le calcul du pourcentage : elle le demande à `remise`. Si le magasin change sa façon d'arrondir, une seule fonction change.

On multiplie avant de diviser. Dans l'autre sens, `20 / 100` donnerait `0`, car la division de deux entiers donne un entier.
