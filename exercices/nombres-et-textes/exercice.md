### Exercice : l'étiquette de prix

Un prix est rangé en centimes. Écrivez l'étiquette à coller en rayon : `Pain : 1,20 €`.

1. Trouvez les euros avec `/` et les centimes restants avec `%`.
2. Rendez le texte avec `format!`.
3. 105 centimes doivent s'écrire `1,05`, pas `1,5`. Dans `format!`, `{centimes:02}` écrit toujours deux chiffres.
