+++
titre = "Vecteurs, textes et tables"
resume = "Ranger beaucoup de valeurs : une liste dans l'ordre, un répertoire où l'on cherche par nom."
minutes = 35
+++

## La liste : Vec

Un panier contient deux articles aujourd'hui, dix demain. `Vec` est une liste qui grandit.

> **Dans la vie.** Une file d'attente : chaque personne a une place, on arrive à la fin, et on peut demander « qui est en troisième ? ».

@code vecteurs-et-tables/examples/courses

`vec![…]` crée la liste avec son contenu, `push` ajoute à la fin. `for article in &panier` **prête** la liste : sans le `&`, la boucle la prendrait et `panier` ne servirait plus ensuite.

Toutes les valeurs ont le même type. Pour des choses différentes, employez une énumération.

## Prendre un élément

Les places se comptent à partir de zéro : la première est `panier[0]`.

| Écriture | Si la place n'existe pas |
|---|---|
| `panier[5]` | Le programme s'arrête |
| `panier.get(5)` | Rend `None`, à vous de décider |

@code vecteurs-et-tables/examples/chercher

Une place se compte avec le type `usize`. Un autre type de nombre est refusé :

@erreur vecteurs-et-tables/erreurs/E0277

Le message `cannot be indexed by u32` propose la bonne direction : déclarez la place en `usize`.

## Le texte est une liste particulière

Un `String` contient des lettres, mais `texte[0]` est refusé. Une lettre comme `é` prend plus de place qu'un `e` : Rust ne veut pas couper une lettre en deux. On parcourt le texte par lettres, par mots ou par lignes :

@code vecteurs-et-tables/examples/texte

## Le répertoire : HashMap et BTreeMap

> **Dans la vie.** Dans un répertoire téléphonique, vous ne lisez pas toutes les pages. Vous allez à la lettre du nom et vous trouvez le numéro. Le nom est la **clé**, le numéro est la **valeur**.

@code vecteurs-et-tables/examples/repertoire

| Table | Ordre du parcours | À choisir |
|---|---|---|
| `HashMap` | Aucun, il peut changer | Quand on cherche seulement par clé |
| `BTreeMap` | Trié par clé | Quand on affiche ou parcourt |

Une clé n'existe qu'une fois. L'insérer de nouveau remplace sa valeur.

## Compter avec entry

`entry` regarde une clé, la crée si elle manque, puis laisse modifier sa valeur :

@code vecteurs-et-tables/examples/votes

```schema
Une voix pour Rust, étape par étape
Chercher : la clé rust existe-t-elle ?
Créer si besoin : elle vaut 0
Modifier : ajouter 1
```

L'étoile de `*voix += 1` veut dire « la valeur derrière ce prêt ». `or_insert` prête la case, et on écrit dedans.

## À vous de jouer

@inclure exercice

@exercice vecteurs-et-tables

## À retenir

1. `Vec` garde l'ordre, et `get` évite un arrêt brutal.
2. Les places commencent à zéro et se comptent en `usize`.
3. Un texte se parcourt avec `chars`, `split_whitespace` ou `lines`.
4. Une table retrouve une valeur par sa clé, et `entry` sert à compter.
