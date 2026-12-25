+++
titre = "Les fonctions"
resume = "Donner un nom à un travail, lui confier des valeurs et récupérer sa réponse."
minutes = 25
+++

## Une machine avec un bouton

Quand un travail revient souvent, on ne le réécrit pas : on lui donne un nom.

> **Dans la vie.** Une machine à café a un bouton. Vous mettez une capsule, vous appuyez, un café sort. Vous n'avez pas besoin de savoir comment l'eau chauffe. Une **fonction** est cette machine : on lui donne quelque chose, elle travaille, elle rend un résultat.

```schema
Une fonction, de l'entrée à la sortie
Vous donnez : des valeurs, appelées paramètres
Elle travaille : les lignes entre ses accolades
Elle rend : une valeur, la réponse
```

Vous en connaissez déjà une : `main`, que Rust appelle au démarrage du programme.

## Écrire et appeler

@code fonctions/examples/saluer

`fn saluer` fabrique la machine. `saluer("Awa")` appuie sur le bouton. Tant que personne ne l'appelle, une fonction ne fait rien.

Entre les parenthèses, chaque paramètre a un nom et un type. Ici le type est obligatoire : c'est la notice de la machine, et on doit pouvoir la lire sans l'ouvrir.

## Rendre une réponse

La flèche `->` annonce le type de la réponse.

@code fonctions/examples/total

La dernière ligne de `total` n'a pas de point-virgule : c'est la réponse. On peut ensuite la ranger dans une variable ou la donner à une autre fonction.

> **Dans la vie.** Le point-virgule ferme un tiroir. Si vous fermez le tiroir, personne ne peut prendre ce qu'il contient.

L'erreur classique est donc d'en mettre un par habitude :

@erreur fonctions/erreurs/E0308

Le message dit `expected u32, found ()` : vous aviez promis un `u32`, et la fonction ne rend rien. Rust écrit ce « rien » avec deux parenthèses vides. Juste dessous, l'aide propose de retirer le point-virgule.

## Sortir plus tôt

`return` rend la réponse tout de suite et quitte la fonction. Il sert à écarter un cas particulier dès le début :

@code fonctions/examples/livraison

Le mot `if`, « si », est le sujet de la prochaine leçon. Pour la réponse finale, on écrit la valeur seule, sans `return`.

## Petites et bien nommées

| Conseil | Pourquoi |
|---|---|
| Un verbe ou un résultat comme nom : `rendre_monnaie`, `total` | On comprend l'appel sans lire la fonction |
| Un seul travail par fonction | Plus facile à tester et à réutiliser |
| Peu de paramètres | On ne se trompe pas dans leur ordre |

Trois traits obliques, `///`, commencent une explication pour les personnes qui utiliseront la fonction. `//` sert à une note pour celles qui liront le code.

## À vous de jouer

@inclure exercice

@exercice fonctions

## À retenir

1. Une fonction donne un nom à un travail.
2. Le type de chaque paramètre est obligatoire, celui de la réponse vient après `->`.
3. La dernière ligne sans point-virgule est la réponse.
4. Une fonction peut en appeler une autre.
