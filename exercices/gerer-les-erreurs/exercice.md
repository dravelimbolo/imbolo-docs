### Exercice : la caisse qui répond

La saisie arrive en texte, comme au clavier. Les montants sont en centimes.

1. Lisez `total` et `billet` avec `parse`. Si l'un des deux n'est pas un nombre, rendez `Probleme::PasUnNombre`.
2. Si le billet est trop petit, rendez `Probleme::BilletTropPetit` avec ce qui manque.
3. Sinon, rendez la monnaie.
