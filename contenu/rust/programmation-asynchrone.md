+++
titre = "Programmation asynchrone"
resume = "Attendre mille réponses sans mille fils : async, await et la bibliothèque Tokio."
minutes = 45
+++

## Attendre n'est pas travailler

Une application web passe son temps à attendre : la base de données, un autre serveur, un disque. Un fil qui attend ne fait rien, mais il occupe de la place.

> **Dans la vie.** Un serveur de restaurant prend une commande, la donne en cuisine, puis s'occupe d'une autre table. Il ne reste pas planté devant le four. Une seule personne sert ainsi dix tables.

| Votre programme | Choisissez |
|---|---|
| Calcule beaucoup | Des [fils](/rust/plusieurs-taches/) |
| Attend beaucoup | L'asynchrone |

## async et await

`async fn` déclare un travail qui peut faire des pauses. `.await` marque l'endroit où il attend, et où l'on peut s'occuper d'autre chose.

@code programmation-asynchrone/examples/commande

Rust fournit `async` et `await`, mais pas la personne qui répartit le travail. C'est le rôle d'une bibliothèque, ici **Tokio**, que `#[tokio::main]` démarre. Imbolo l'utilise aussi.

## Une recette n'est pas un plat

Appeler une fonction `async` ne lance rien. On obtient une promesse, comme une recette écrite sur une carte. C'est `.await` qui la fait cuisiner.

@code programmation-asynchrone/examples/promesse

Si vous oubliez `.await`, le compilateur prévient : `futures do nothing unless you .await or poll them`.

## Tout lancer ensemble

Deux `.await` à la suite attendent l'un après l'autre. `join!` fait avancer les deux en même temps :

@code programmation-asynchrone/examples/ensemble

```schema
Un café de 30 ms et un pain de 50 ms
L'un après l'autre : 30 + 50, donc 80 ms
Ensemble avec join! : le plus long, donc 50 ms
```

| Outil | Effet |
|---|---|
| `tokio::join!(a, b)` | Attend les deux |
| `tokio::try_join!(a, b)` | S'arrête à la première erreur |
| `tokio::select!` | Garde le premier arrivé |
| `tokio::spawn(a)` | Lance une tâche indépendante, sans l'attendre |
| `tokio::time::timeout(durée, a)` | Abandonne après un délai |

## Où peut-on attendre ?

@erreur programmation-asynchrone/erreurs/E0728

`await` n'est permis que dans une fonction `async`. Celle-ci sera attendue par une autre fonction `async`, et ainsi de suite jusqu'à `main`.

## Les deux pièges

1. **Bloquer le serveur.** `std::thread::sleep` ou un long calcul dans une tâche asynchrone immobilise la personne qui sert toutes les tables. Employez `tokio::time::sleep`, et `tokio::task::spawn_blocking` pour un calcul long.
2. **Garder une clé pendant une pause.** Ne tenez pas un `Mutex` ouvert en traversant un `.await` : les autres attendraient aussi.

## Fixer une limite

Un service qui ne répond pas ne doit pas bloquer le vôtre :

@code programmation-asynchrone/examples/limite

## À vous de jouer

@inclure exercice

@exercice programmation-asynchrone

## À retenir

1. L'asynchrone sert à attendre beaucoup, pas à calculer plus vite.
2. Une fonction `async` ne fait rien avant `.await`.
3. `join!` attend plusieurs choses à la fois.
4. Ne bloquez jamais dans une tâche asynchrone, et fixez une limite à chaque attente.
