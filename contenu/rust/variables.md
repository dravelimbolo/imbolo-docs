+++
titre = "Ranger des valeurs : les variables"
resume = "Donner un nom à une valeur, la réutiliser et décider si elle a le droit de changer."
minutes = 25
+++

## Une boîte avec une étiquette

Un programme manipule des valeurs : un prix, un nom, un nombre d'articles. Pour s'en resservir, il faut leur donner un nom.

> **Dans la vie.** Dans un placard, vous collez l'étiquette « sucre » sur un bocal. Ensuite, vous demandez « le sucre », sans décrire le contenu. Une **variable** est cette étiquette posée sur une valeur.

En Rust, on colle l'étiquette avec `let` :

@code variables/examples/ticket

![Deux bocaux étiquetés. Le bocal produit contient le texte Pain, le bocal prix contient le nombre 120.](/images/variables-bocaux.svg)

Dans `println!`, un nom entre accolades est remplacé par sa valeur. `{prix}` devient `120`.

Remarquez les guillemets : `"Pain"` est un texte, `120` est un nombre. Un nombre s'écrit sans guillemets.

## Le bocal est fermé

Par défaut, une variable ne change plus. Essayons quand même :

@erreur variables/erreurs/E0384

Le compilateur répond avec le code `E0384` : on ne peut pas donner deux fois une valeur à une variable fermée.

> **Dans la vie.** Un prix imprimé sur une étiquette ne change pas pendant que vous faites la queue. Vous pouvez compter dessus. Rust vous donne la même garantie : si vous lisez `let prix = 120`, `prix` vaudra encore 120 vingt lignes plus bas.

## Ouvrir le bocal avec mut

Certaines valeurs doivent changer, comme le nombre d'articles d'un panier. Le mot `mut`, pour « mutable », l'autorise :

@code variables/examples/panier

```schema
Ce qui se passe à la ligne articles = articles + 2
Lire : articles vaut 1
Calculer : 1 + 2 donne 3
Ranger : articles vaut maintenant 3
```

Le signe `=` ne pose pas une question. Il veut dire « range à gauche le résultat de droite ». Plus tard, vous verrez souvent la forme courte `articles += 2`, qui fait la même chose.

| Vous écrivez | La valeur peut changer | Pour quoi faire |
|---|---|---|
| `let prix = 120;` | Non | Un prix, un nom, une date de naissance |
| `let mut articles = 1;` | Oui | Un compteur, un score, un total en cours |

Commencez toujours sans `mut`. Le compilateur vous dira s'il en faut un.

## Chaque valeur a un type

Le **type** dit quelle sorte de valeur contient la variable. On ne met pas de la soupe dans une boîte à œufs, et on n'additionne pas un prix et un prénom.

Rust devine souvent le type. Vous pouvez aussi l'écrire après deux points : `let prix: u32 = 120;`.

| Type | Ce qu'il contient | Exemple |
|---|---|---|
| `u32` | Un nombre entier, jamais négatif | `120` |
| `i32` | Un nombre entier, négatif ou non | `-5` |
| `f64` | Un nombre à virgule, écrit avec un point | `1.5` |
| `bool` | Vrai ou faux | `true` |
| `&str` | Un texte | `"Pain"` |

Pour de l'argent, comptez en centimes avec un nombre entier. Les nombres à virgule sont parfois arrondis, et une caisse ne doit pas perdre un centime.

## Réutiliser un nom

On peut écrire `let` une seconde fois avec le même nom. L'ancienne étiquette est décollée et posée sur une nouvelle valeur, qui peut avoir un autre type :

@code variables/examples/masquage

La deuxième ligne prend le texte, passe ses caractères en revue et les compte.

Ce n'est pas la même chose que `mut` : ici, on crée une nouvelle variable. Cela évite d'inventer `saisie2` ou `saisie_nombre`.

## À vous de jouer

L'exercice se trouve dans le dépôt de ce site. Téléchargez-le une fois :

```bash
git clone https://github.com/dravelimbolo/imbolo-docs
cd imbolo-docs
```

@exercice variables

## À retenir

1. `let` donne un nom à une valeur.
2. Une variable ne change pas, sauf si on écrit `let mut`.
3. Le type dit quelle sorte de valeur elle contient, et Rust le devine souvent.
4. L'argent se compte en centimes, avec des nombres entiers.
