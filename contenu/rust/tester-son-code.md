+++
titre = "Tester son code"
resume = "Écrire de petits contrôles qui vérifient le programme à votre place, aujourd'hui et dans un an."
minutes = 35
+++

## Un contrôle qui ne se fatigue pas

Vous vérifiez un programme en le lançant et en regardant. Au dixième changement, vous ne regardez plus tout.

> **Dans la vie.** Un détecteur de fumée ne sert à rien les jours tranquilles. Mais il veille pendant que vous dormez, et il sonne le jour où il faut. Un **test** est ce détecteur, posé sur une partie du programme.

Depuis la première leçon, vous lancez `cargo test`. Voyons comment écrire ces tests.

## Votre premier test

@source tester-son-code/src/panier.rs

| Morceau | Rôle |
|---|---|
| `#[cfg(test)]` | Ce module n'existe que pendant les tests |
| `use super::*` | Accès aux fonctions du fichier |
| `#[test]` | Cette fonction est un test |
| `assert_eq!(a, b)` | Échoue si `a` et `b` sont différents, en montrant les deux |
| `assert!(condition)` | Échoue si la condition est fausse |

```bash
cargo test -p tester-son-code
```

## Trois temps

Un test se lit comme une petite histoire :

```schema
Les trois temps d'un test
Préparer : créer les valeurs de départ
Agir : appeler la fonction
Vérifier : comparer avec ce que l'on attend
```

Donnez-lui un nom qui dit la règle : `refuse_un_panier_vide` vaut mieux que `test_2`. Quand il échoue, son nom suffit à comprendre.

## Que faut-il tester ?

Les pannes se cachent aux bords, rarement au milieu.

| Cherchez | Exemple |
|---|---|
| Le cas normal | Un panier de deux articles |
| Le vide | Aucun article |
| La limite, juste avant et juste après | 4999 et 5000 centimes pour la livraison offerte |
| Le refus | Un âge écrit en lettres |

Un test par règle, pas un test par ligne de code.

## Où les ranger ?

| Endroit | Voit | Pour |
|---|---|---|
| Dans le fichier, `mod tests` | Tout, même le privé | Un détail interne |
| Dans le dossier `tests` | Seulement ce qui est `pub` | Ce que voient les utilisateurs |
| Dans un commentaire `///` | Seulement ce qui est `pub` | Un exemple qui reste juste |

Le troisième surprend : un exemple écrit dans la documentation est compilé et exécuté par `cargo test`. Une documentation ne peut donc plus mentir en silence.

## Commencer par le test

Face à un défaut, écrivez d'abord un test qui le montre. Il est rouge. Corrigez : il devient vert. Vous avez la preuve que le défaut est parti, et il ne pourra pas revenir sans sonner.

## À vous de jouer

@inclure exercice

Cette fois, la fonction est déjà écrite. Elle a l'air juste, mais les tests ne sont pas de cet avis.

@exercice tester-son-code

## À retenir

1. Un test est une fonction marquée `#[test]` qui vérifie une règle.
2. Préparer, agir, vérifier.
3. Testez le vide, les limites et les refus.
4. Un défaut se corrige en commençant par le test qui le montre.
