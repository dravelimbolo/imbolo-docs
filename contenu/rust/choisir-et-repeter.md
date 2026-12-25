+++
titre = "Choisir et répéter"
resume = "Prendre une décision avec if et match, recommencer un geste avec for et while."
minutes = 30
+++

## Choisir avec if

Jusqu'ici, un programme suivait toujours le même chemin. `if` lui permet de choisir.

> **Dans la vie.** S'il pleut, je prends un parapluie, sinon je prends des lunettes de soleil. Vous regardez dehors, puis vous faites une seule des deux choses.

@code choisir-et-repeter/examples/meteo

Entre `if` et l'accolade, il faut un vrai ou faux. `else if` ajoute un cas, `else` attrape tout le reste.

Un `if` peut aussi donner une valeur, comme à la dernière étape de l'exemple. Les deux côtés doivent alors rendre le même type.

## Choisir avec match

Quand il y a beaucoup de cas, `match` est plus lisible.

@code choisir-et-repeter/examples/horaires

> **Dans la vie.** Un tri postal a une case par ville et une case « autres destinations ». Chaque lettre tombe dans une case, et une seule. `match` fait ce tri, et `_` est la case des autres.

Rust vérifie qu'aucune lettre ne peut rester par terre. Si un cas manque, il refuse :

@erreur choisir-et-repeter/erreurs/E0004

Le message `non-exhaustive patterns` veut dire « des cas ne sont pas prévus », et il les nomme. C'est une protection : un oubli se voit avant de lancer le programme.

| Dans un `match` | Attrape |
|---|---|
| `7` | Seulement 7 |
| `6 \| 7` | 6 ou 7 |
| `1..=5` | De 1 à 5, les deux compris |
| `_` | Tout le reste |

## Répéter avec for

`for` fait le même geste pour chaque élément.

@code choisir-et-repeter/examples/invitations

`1..=3` compte de 1 à 3. Sans le signe égal, `1..3` s'arrête avant 3. Compter à partir de zéro et s'arrêter avant la fin est une habitude en programmation, mais on s'y trompe souvent : lisez toujours le signe.

## Répéter avec while

Quand on ne sait pas d'avance combien de fois recommencer, `while` répète tant que la condition est vraie.

@code choisir-et-repeter/examples/tirelire

```schema
Un tour de boucle while
Vérifier : la condition est-elle vraie ?
Travailler : faire les lignes entre accolades
Recommencer : revenir à la vérification
```

Si rien ne change dans la boucle, la condition reste vraie et le programme ne s'arrête plus. Appuyez sur Ctrl+C pour en sortir : cela arrive à tout le monde.

| Vous voulez | Boucle |
|---|---|
| Un geste pour chaque élément | `for` |
| Recommencer tant qu'une condition est vraie | `while` |
| Recommencer jusqu'à un `break` | `loop` |

## À vous de jouer

@inclure exercice

@exercice choisir-et-repeter

## À retenir

1. `if` choisit un chemin, et peut donner une valeur.
2. `match` trie tous les cas, et Rust refuse un oubli.
3. `for` parcourt, `while` recommence tant que c'est vrai.
4. Une boucle `while` doit faire avancer quelque chose.
