### Exercice : les frais de livraison

Les deux types sont déjà écrits : `Livraison`, avec ses trois cas, et `Commande`.

1. `Livraison::frais` rend le prix en centimes : 0 pour un retrait, 300 plus 50 par kilomètre à domicile, 1500 en express.
2. `Commande::total` rend le montant plus les frais. Si un bon de réduction existe, enlevez-le.
3. Le bon ne peut pas rendre le total négatif : `a.saturating_sub(b)` s'arrête à zéro.
