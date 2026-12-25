+++
titre = "Plusieurs tâches à la fois"
resume = "Répartir un travail entre plusieurs fils d'exécution, sans qu'ils se marchent dessus."
minutes = 45
+++

## Plusieurs personnes en cuisine

Votre ordinateur a plusieurs cœurs. Un programme ordinaire n'en utilise qu'un.

> **Dans la vie.** Seul en cuisine, vous épluchez, puis vous coupez, puis vous cuisez. À trois, chacun prend une tâche et le repas est prêt plus tôt. Mais il faut s'organiser : un seul couteau, et chacun doit savoir quand les autres ont fini.

Chaque personne est un **fil d'exécution**, `thread` en anglais.

@code plusieurs-taches/examples/cuisine

`spawn` lance le travail tout de suite et rend une poignée. `join` attend la fin et récupère la réponse. Les trois travaillent en même temps, mais on lit leurs réponses dans l'ordre choisi.

`join` rend un `Result` : si une tâche a paniqué, on l'apprend ici, et le reste du programme continue.

## À qui appartiennent les ingrédients ?

@erreur plusieurs-taches/erreurs/E0373

La tâche pourrait durer plus longtemps que la fonction qui possède `legume`. Rust refuse le prêt et propose `move` : la tâche emporte la valeur avec elle. C'est la règle de la propriété, qui protège aussi entre plusieurs fils.

## Prêter à plusieurs, le temps d'un travail

`thread::scope` garantit que tout le monde a fini avant de sortir. On peut donc prêter sans donner :

@code plusieurs-taches/examples/equipe

`chunks` coupe la liste en morceaux, un par personne.

## Un seul couteau : Mutex

Quand plusieurs fils modifient la même valeur, il faut un tour de rôle.

> **Dans la vie.** La clé des toilettes d'un café. Une seule personne l'a à la fois. Les autres attendent, et on la rend en sortant.

@code plusieurs-taches/examples/compteur

`Mutex` range la valeur derrière une serrure. `lock` attend la clé, puis donne l'accès. La clé est rendue toute seule à la fin du bloc. On ne peut pas oublier de la prendre : sans elle, la valeur est inaccessible.

Avec `thread::spawn`, où rien ne garantit la fin, on place le `Mutex` dans un `Arc`, un propriétaire partagé dont chaque fil reçoit une copie.

## Se passer des messages

Souvent, on n'a pas besoin de partager : il suffit d'envoyer.

@code plusieurs-taches/examples/messages

La boucle s'arrête quand le dernier expéditeur disparaît. Voilà pourquoi `envoi` est déplacé dans la tâche.

| Besoin | Outil |
|---|---|
| Découper un calcul | `thread::scope` et `chunks` |
| Envoyer des résultats au fil de l'eau | `mpsc::channel` |
| Modifier une valeur commune | `Mutex` |
| Attendre beaucoup de réponses du réseau | L'[asynchrone](/rust/programmation-asynchrone/) |

## Ce que Rust garantit, et le reste

Deux fils ne peuvent pas modifier la même valeur en même temps sans protection : cela ne compile pas. En revanche, deux fils peuvent s'attendre mutuellement pour toujours, si chacun garde une clé et veut celle de l'autre. Prenez toujours les clés dans le même ordre, et gardez-les le moins longtemps possible.

## À vous de jouer

@inclure exercice

@exercice plusieurs-taches

## À retenir

1. `spawn` lance, `join` attend et récupère.
2. `move` donne les valeurs à la tâche, `scope` permet de les prêter.
3. `Mutex` donne l'accès à un fil à la fois.
4. Quand c'est possible, envoyez des messages au lieu de partager.
