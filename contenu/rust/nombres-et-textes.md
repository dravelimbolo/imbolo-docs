+++
titre = "Les nombres, le texte et le vrai ou faux"
resume = "Calculer, écrire une phrase et répondre par oui ou par non : les valeurs de tous les programmes."
minutes = 25
+++

## Trois familles de valeurs

Presque tout ce qu'un programme manipule entre dans trois familles.

> **Dans la vie.** Sur un ticket de caisse, il y a des nombres (les prix), du texte (le nom des articles) et des réponses par oui ou non (payé, remboursable). On additionne les prix, pas les noms : chaque famille a ses propres gestes.

| Famille | Question | Exemple |
|---|---|---|
| Nombre | Combien ? | `120` |
| Texte | Quoi, qui ? | `"Pain"` |
| Vrai ou faux | Oui ou non ? | `true` |

## Calculer avec des nombres entiers

@code nombres-et-textes/examples/partage

La division de deux nombres entiers donne un nombre entier. Rust ne jette pas la suite : `%` donne ce qui reste.

> **Dans la vie.** Vous partagez 17 œufs dans des boîtes de 6. Vous remplissez 2 boîtes, et il reste 5 œufs sur la table. `/` compte les boîtes, `%` compte les œufs restants.

| Signe | Calcul | Exemple | Résultat |
|---|---|---|---|
| `+` | Ajouter | `17 + 6` | `23` |
| `-` | Retirer | `17 - 6` | `11` |
| `*` | Multiplier | `17 * 6` | `102` |
| `/` | Partager | `17 / 6` | `2` |
| `%` | Ce qui reste | `17 % 6` | `5` |

## Les nombres à virgule

Un nombre à virgule s'écrit avec un point, comme `1.5`. Son type est `f64`. Il sert aux mesures : une taille, une température, une moyenne.

@code nombres-et-textes/examples/moyenne

`{moyenne:.1}` demande un seul chiffre après la virgule. Sans cela, Rust afficherait tous ceux qu'il connaît.

Un entier et un nombre à virgule ne se mélangent pas :

@erreur nombres-et-textes/erreurs/E0277

Le compilateur répond `cannot multiply a float by an integer` : on ne multiplie pas un nombre à virgule par un entier. Il ne choisit pas à votre place, car convertir peut faire perdre de la précision. À vous de le dire, avec `f64::from(nombre)`, ou d'écrire `3.0` au lieu de `3`.

## Construire un texte

Un texte entre guillemets est figé : son type est `&str`. Pour fabriquer un texte ou l'allonger, on emploie `String`.

@code nombres-et-textes/examples/etiquette

`format!` ressemble à `println!`, mais il rend le texte au lieu de l'afficher. C'est l'outil que vous utiliserez le plus.

| Vous avez | Type | Comparaison |
|---|---|---|
| `"Pain"` | `&str` | Une affiche imprimée : on la lit |
| `String::from("Pain")` | `String` | Un tableau blanc : on peut écrire à la suite |

## Répondre par vrai ou faux

Une comparaison donne toujours `true` ou `false`. Ce type s'appelle `bool`.

@code nombres-et-textes/examples/entree

| Signe | Se lit |
|---|---|
| `==` | Est égal à |
| `!=` | Est différent de |
| `<`, `<=` | Plus petit, plus petit ou égal |
| `&&` | Et : les deux doivent être vrais |
| `\|\|` | Ou : un seul suffit |
| `!` | Le contraire |

Attention au piège : `=` range une valeur, `==` pose une question.

## À vous de jouer

@inclure exercice

@exercice nombres-et-textes

## À retenir

1. La division de deux entiers donne un entier, et `%` donne le reste.
2. Un entier et un nombre à virgule ne se mélangent pas sans conversion.
3. `&str` se lit, `String` se construit, `format!` fabrique un `String`.
4. Une comparaison donne `true` ou `false`.
