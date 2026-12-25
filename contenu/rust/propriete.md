+++
titre = "La propriété : à qui appartient cette valeur ?"
resume = "La grande idée de Rust : chaque valeur a un seul propriétaire, et cela évite toute une famille de pannes."
minutes = 30
+++

## Un livre, une seule personne

Dans la mémoire de l'ordinateur, chaque texte, chaque liste prend de la place. Il faut la rendre quand on n'en a plus besoin. Trop tôt, le programme lit n'importe quoi. Jamais, la mémoire se remplit.

Beaucoup de langages emploient un gardien qui fait le tour pour ramasser ce qui traîne. Rust a une autre idée : chaque valeur a un **propriétaire**, et un seul.

> **Dans la vie.** Vous avez un livre. Vous le donnez à Awa : il est maintenant chez Awa, plus chez vous. Quand Awa déménage et vide ses étagères, le livre part aussi. À chaque instant, on sait chez qui il est.

```schema
La vie d'une valeur
Naître : le texte « Contes » est rangé dans livre
Changer de mains : chez_awa reçoit livre
Disparaître : à l'accolade fermante de son propriétaire
```

## Donner, c'est ne plus avoir

@erreur propriete/erreurs/E0382

Le message `borrow of moved value` veut dire « cette valeur a été donnée ». Rust montre la ligne où elle est partie. On appelle cela un **déplacement**.

Ce refus surprend au début. Il évite que deux parties du programme croient toutes les deux posséder la même chose, et que l'une la jette pendant que l'autre la lit.

## Donner à une fonction

Appeler une fonction avec une valeur, c'est aussi la donner. La fonction peut la rendre avec sa réponse :

@code propriete/examples/relieur

> **Dans la vie.** Vous confiez votre livre à un relieur. Pendant ce temps, vous ne l'avez plus. Il vous le rend avec une couverture neuve.

## Faire une copie

Si vous voulez garder le vôtre, demandez une copie avec `clone` :

@code propriete/examples/copie

Copier un gros livre prend du temps et du papier. `clone` se voit dans le code pour cette raison : c'est un choix, pas un accident.

## Les petites valeurs se copient seules

@code propriete/examples/nombres

Un nombre est si petit que Rust le recopie toujours. Personne ne se dispute un numéro de téléphone : chacun note le sien.

| Type | Quand on écrit `let b = a;` |
|---|---|
| `u32`, `f64`, `bool`, `char` | `a` est recopié, les deux servent |
| `String`, listes | `a` est donné, seul `b` sert |

Faut-il donner et reprendre sans cesse ? Non : la prochaine leçon montre comment **prêter**.

## À vous de jouer

@inclure exercice

@exercice propriete

## À retenir

1. Une valeur a un seul propriétaire à la fois.
2. L'assigner ou la passer à une fonction la donne.
3. `clone` fait une copie, et cela se voit.
4. Les nombres et les `bool` se recopient seuls.
5. Quand le propriétaire disparaît, la valeur aussi, sans gardien.
