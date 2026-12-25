+++
titre = "Structures et énumérations"
resume = "Créer ses propres types : une fiche qui réunit des informations, une liste de cas possibles."
minutes = 35
+++

## Une fiche à remplir

Un produit a un nom, un prix, un stock. Trois variables séparées finissent par se mélanger. Une **structure** les réunit.

> **Dans la vie.** À la bibliothèque, chaque livre a une fiche : titre, auteur, nombre de pages. Toutes les fiches ont les mêmes cases, remplies différemment.

@code structures-et-enumerations/examples/fiche

`struct Produit` dessine la fiche vide. `Produit { … }` en remplit une. Le point lit une case.

## Des gestes attachés à la fiche

Un bloc `impl` range à côté du type les fonctions qui vont avec. On les appelle des **méthodes**.

@code structures-et-enumerations/examples/methodes

| Premier paramètre | Droit | Exemple |
|---|---|---|
| `&self` | Lire la fiche | `valeur_du_stock` |
| `&mut self` | La modifier | `vendre` |
| `self` | La prendre pour soi | Transformer en autre chose |
| Aucun | Pas encore de fiche | `Produit::nouveau`, qui en crée une |

C'est la règle du prêt de la leçon précédente, avec un nom plus court.

## Un cas parmi plusieurs

Une **énumération** liste les cas possibles. Une valeur est toujours dans un seul de ces cas, et chaque cas peut emporter ses propres informations.

> **Dans la vie.** Au restaurant, vous payez en espèces, par carte ou avec un ticket. C'est l'un des trois. Pour la carte on garde les quatre derniers chiffres, pour les espèces la somme reçue.

@code structures-et-enumerations/examples/paiement

`match` ouvre le bon tiroir et donne accès à ce qu'il contient.

Ajoutez un jour un quatrième cas, et Rust vous montrera chaque `match` à compléter :

@erreur structures-et-enumerations/erreurs/E0004

## L'absence a un nom : Option

« Rien » est une réponse possible : la personne n'a pas de téléphone, le produit n'existe pas. Rust a une énumération pour cela, `Option`, avec deux cas : `Some`, il y a quelque chose, et `None`, il n'y a rien.

@code structures-et-enumerations/examples/telephone

On ne peut pas oublier le cas vide : le compilateur oblige à ouvrir la boîte avant d'utiliser son contenu. Dans beaucoup de langages, cet oubli est la panne la plus fréquente.

Quand un seul cas vous intéresse, `if let` est plus court que `match`.

## À vous de jouer

@inclure exercice

@exercice structures-et-enumerations

## À retenir

1. `struct` réunit des informations : ceci **et** cela.
2. `enum` liste des cas : ceci **ou** cela.
3. `impl` attache des méthodes à un type.
4. `Option` dit clairement qu'une valeur peut manquer.
