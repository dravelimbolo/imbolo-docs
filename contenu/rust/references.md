+++
titre = "Prêter sans donner : les références"
resume = "Laisser une fonction lire ou modifier une valeur, puis la garder."
minutes = 30
+++

## Prêter son livre

Donner puis reprendre est fatigant. Le plus souvent, on veut seulement montrer.

> **Dans la vie.** Vous prêtez un livre à Awa pour la soirée. Il reste à vous. Awa peut le lire, pas le vendre. Demain, il est de retour sur votre étagère.

En Rust, le signe `&` prête une valeur. Le résultat s'appelle une **référence**.

@code references/examples/preter

`compter` demande un `&str` : « prêtez-moi un texte à lire ». Après l'appel, `livre` est toujours là.

## Prêter pour modifier

Un prêt simple ne permet que de lire. Pour laisser modifier, il faut le dire des deux côtés, avec `&mut` :

@code references/examples/annoter

> **Dans la vie.** Prêter un cahier « pour le lire » ou « pour écrire dedans », ce n'est pas la même promesse. `&mut` est l'autorisation d'écrire, et on la voit à l'endroit de l'appel.

## La règle du cahier

Tant qu'une personne écrit dans le cahier, personne d'autre ne doit le lire : la page pourrait changer sous ses yeux. Rust applique cette règle :

| En même temps | Autorisé |
|---|---|
| Plusieurs lectures, `&` | Oui |
| Une seule écriture, `&mut` | Oui |
| Une écriture et une lecture | Non |
| Deux écritures | Non |

Voici ce qui arrive si on l'oublie :

@erreur references/erreurs/E0502

`lecture` regarde encore la liste au moment où `push_str` veut l'agrandir. Pour grandir, le texte peut devoir changer de place dans la mémoire : `lecture` regarderait un endroit vide. Dans d'autres langages, ce défaut passe et se voit un jour, en production.

La correction est souvent simple : finir de lire avant d'écrire.

@code references/examples/ordre

Un prêt s'arrête à sa dernière utilisation. Dès que `lecture` ne sert plus, l'écriture est permise.

## Que choisir pour un paramètre ?

| La fonction veut | Paramètre |
|---|---|
| Lire un texte | `&str` |
| Modifier la valeur de l'appelant | `&mut String` |
| Garder la valeur pour elle | `String` |

Dans le doute, commencez par prêter en lecture. Le compilateur vous dira s'il faut plus.

## À vous de jouer

@inclure exercice

@exercice references

## À retenir

1. `&` prête en lecture, `&mut` prête en écriture.
2. Le propriétaire garde sa valeur après le prêt.
3. Plusieurs lectures, ou une seule écriture, jamais les deux.
4. Un prêt finit à sa dernière utilisation.
