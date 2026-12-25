`total` ne sait pas ce qu'elle additionne. Elle sait seulement que chaque élément a un `prix`. Ajouter demain un type `Billet` ne la changerait pas.

`moins_cher` est générique : elle rend un élément du même type que la liste, et l'appelant garde l'accès à toutes ses cases. Avec `dyn`, on aurait perdu cette information.
