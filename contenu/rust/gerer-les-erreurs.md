+++
titre = "Gérer les erreurs"
resume = "Prévoir ce qui peut mal se passer et répondre clairement, au lieu de s'arrêter net."
minutes = 35
+++

## Deux sortes de problèmes

> **Dans la vie.** Au guichet, il manque un papier dans votre dossier : on vous le dit, et vous revenez avec. Si le bâtiment prend feu, on évacue. Le premier problème est prévu, le second arrête tout.

| Problème | En Rust | Exemple |
|---|---|---|
| Prévu : la vie normale du programme | `Result` | Saisie incorrecte, fichier absent |
| Défaut du programme lui-même | `panic!` | Un calcul que l'on croyait impossible |

Une **panique** arrête le programme avec un message. Vous en avez déjà vu une : un `u32` qui descend sous zéro.

## Une réponse à deux cas

`Result` est une énumération avec deux cas : `Ok`, voici la réponse, et `Err`, voici ce qui n'a pas marché.

@code gerer-les-erreurs/examples/lire

`parse` essaie de lire un nombre dans un texte. Il ne peut pas promettre d'y arriver : il rend donc un `Result`, et `match` traite les deux cas.

Le type de la réponse le dit : `Result<u32, String>` se lit « un `u32`, ou un `String` qui explique le problème ».

## Passer le problème avec ?

Souvent, la fonction ne sait pas quoi faire du problème. Elle le transmet à celle qui l'a appelée. Le signe `?` fait ce travail :

@code gerer-les-erreurs/examples/transmettre

```schema
Ce que fait le point d'interrogation
Regarder : est-ce Ok ou Err ?
Si Ok : prendre la valeur et continuer
Si Err : quitter la fonction en rendant l'erreur
```

> **Dans la vie.** Une personne à l'accueil reçoit une demande qu'elle ne peut pas traiter. Elle ne l'invente pas, elle la transmet au service concerné.

`?` ne marche que dans une fonction qui peut elle-même rendre une erreur :

@erreur gerer-les-erreurs/erreurs/E0277

`main` a promis de ne rien rendre, elle n'a donc nulle part où envoyer l'erreur. Traitez-la avec `match`, ou changez la promesse de la fonction.

## Des erreurs qui ont un nom

Un texte suffit pour débuter. Dans un vrai programme, une énumération permet à l'appelant de réagir selon le cas :

@code gerer-les-erreurs/examples/nommer

`map_err` transforme l'erreur sans toucher à la réponse. `#[derive(Debug)]` demande à Rust d'écrire lui-même de quoi afficher le type avec `{:?}`, pratique pour chercher un défaut.

## Et unwrap ?

Vous verrez souvent `.unwrap()` dans des exemples. Il dit : « donne la valeur, et arrête tout s'il y a un problème ». C'est pratique pour un essai, dangereux dans un vrai programme : la personne qui l'utilise verrait un arrêt brutal au lieu d'une explication.

| Vous voulez | Écrivez |
|---|---|
| Traiter les deux cas | `match` |
| Transmettre le problème | `?` |
| Une valeur de secours | `.unwrap_or(0)` |
| Transformer une absence en erreur | `.ok_or("absent")` |

## À vous de jouer

@inclure exercice

Reprenons la caisse de la boulangerie, qui s'arrêtait net quand le billet était trop petit.

@exercice gerer-les-erreurs

## À retenir

1. `Result` rend une réponse ou une erreur, et on ne peut pas l'ignorer sans avertissement.
2. `?` transmet l'erreur à l'appelant.
3. Une énumération donne un nom à chaque erreur.
4. `unwrap` est pour les essais.
