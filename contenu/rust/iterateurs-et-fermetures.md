+++
titre = "Itérateurs et fermetures"
resume = "Traiter une liste comme sur une chaîne de montage : garder, transformer, réunir."
minutes = 40
+++

## Une petite fonction sans nom

Une **fermeture** est une fonction écrite sur place, entre deux barres. Elle peut utiliser les variables qui l'entourent.

@code iterateurs-et-fermetures/examples/remise

> **Dans la vie.** « Pour ce client, enlève 10 % » : une consigne donnée de vive voix, valable ici, qui n'a pas besoin d'une affiche au mur. Une fonction nommée est l'affiche.

`remise` n'est pas un paramètre : la fermeture l'a vue en passant et s'en souvient.

## La chaîne de montage

Un **itérateur** donne les éléments un par un. On y branche des postes de travail :

@code iterateurs-et-fermetures/examples/chaine

> **Dans la vie.** Sur un tapis roulant, des fruits défilent. Une personne retire les abîmés, la suivante lave, la dernière remplit la caisse. Chaque fruit passe devant tout le monde, et personne n'attend que tous les fruits soient triés.

```schema
Le trajet d'un prix
iter : sortir les prix un par un
filter : garder ceux qui conviennent
map : transformer chacun
sum : réunir le tout
```

| Poste | Rôle | Rend |
|---|---|---|
| `filter` | Garder ou jeter | Un itérateur |
| `map` | Transformer | Un itérateur |
| `enumerate` | Ajouter le numéro | Un itérateur |
| `take` | S'arrêter après quelques éléments | Un itérateur |
| `collect` | Ranger dans une liste ou une table | Une collection |
| `sum`, `count`, `max` | Réduire à une seule valeur | Une valeur |
| `any`, `all`, `find` | Chercher | Vrai ou faux, ou un élément |

## Rien ne bouge sans la fin

Les postes attendent qu'on tire les produits au bout. Sans `collect`, `sum` ou une boucle, il ne se passe rien, et le compilateur vous prévient : `iterators are lazy`.

L'avantage : on ne fabrique que ce qui sert. Ici, la recherche s'arrête au premier trouvé.

@code iterateurs-et-fermetures/examples/paresse

## Dire où l'on range

`collect` sait remplir beaucoup de collections. Il faut lui dire laquelle :

@erreur iterateurs-et-fermetures/erreurs/E0282

Écrivez le type sur la variable : `let majuscules: Vec<String> = …`. Souvent, le type de la réponse de la fonction suffit.

Une astuce très utile : ranger des `Result` dans un `Result<Vec<_>, _>`. La chaîne s'arrête à la première erreur.

@code iterateurs-et-fermetures/examples/tout_lire

## Trois façons de parcourir

| Écriture | Donne | La liste ensuite |
|---|---|---|
| `liste.iter()` | Des prêts en lecture | Toujours là |
| `liste.iter_mut()` | Des prêts en écriture | Toujours là, modifiée |
| `liste.into_iter()` | Les valeurs elles-mêmes | Consommée |

## Boucle ou chaîne ?

Les deux sont aussi rapides. Une chaîne dit **ce que l'on veut**, une boucle dit **comment faire**. Choisissez la plus lisible : au-delà de quatre ou cinq postes, une boucle ou une fonction nommée est souvent plus claire.

## À vous de jouer

@inclure exercice

@exercice iterateurs-et-fermetures

## À retenir

1. Une fermeture est une petite fonction qui se souvient de ce qui l'entoure.
2. `filter` garde, `map` transforme, `collect` range.
3. Rien ne se passe tant que personne ne demande le résultat.
4. `iter` prête, `into_iter` donne.
