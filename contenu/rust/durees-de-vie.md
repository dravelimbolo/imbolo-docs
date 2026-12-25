+++
titre = "Durées de vie"
resume = "Comprendre ce que Rust vérifie quand on garde un prêt, et lire sans peur le signe 'a."
minutes = 35
+++

## Un prêt ne dure pas plus que la chose prêtée

> **Dans la vie.** Vous notez l'adresse d'un ami. Il déménage et la maison est démolie. Votre papier existe encore, mais il mène à un terrain vide. Une adresse n'est utile que tant que la maison est debout.

Une référence est cette adresse. Rust vérifie que la maison reste debout aussi longtemps que quelqu'un a le papier :

@erreur durees-de-vie/erreurs/E0597

`prenom` disparaît à l'accolade fermante, alors que `adresse` sert encore après. Le message le dit : `borrowed value does not live long enough`, la valeur prêtée ne vit pas assez longtemps.

Le temps pendant lequel une référence est valable s'appelle sa **durée de vie**. Rust la calcule seul, presque toujours.

## Quand Rust pose la question

Cette fonction rend l'un des deux textes qu'elle a reçus :

@erreur durees-de-vie/erreurs/E0106

`missing lifetime specifier` : la réponse est une adresse, mais laquelle des deux maisons ? L'appelant doit savoir laquelle garder debout. On répond avec un nom qui commence par une apostrophe :

@code durees-de-vie/examples/plus_long

`<'a>` se lit : « il existe une durée, appelons-la a ». Les deux textes vivent au moins ce temps-là, donc la réponse aussi.

```schema
Lire la signature plus_long<'a>
Les entrées : deux textes valables pendant 'a
La promesse : la réponse vient de l'un d'eux
La conséquence : tant qu'on garde la réponse, on garde les deux textes
```

Écrire `'a` ne fait pas vivre une valeur plus longtemps. C'est une étiquette qui explique un lien, rien de plus.

## Pourquoi on l'écrit si peu

Quand une seule référence entre, la réponse ne peut venir que d'elle. Rust le comprend sans aide :

@code durees-de-vie/examples/premier_mot

| Situation | Faut-il écrire `'a` ? |
|---|---|
| Une seule référence en entrée | Non |
| Une méthode avec `&self` | Non, la réponse est liée à `self` |
| Plusieurs références, une en sortie | Oui |
| Une structure qui garde une référence | Oui |

## Une structure qui garde un prêt

@code durees-de-vie/examples/extrait

`Extrait` ne contient pas le texte, seulement l'adresse d'un morceau. Il ne peut donc pas survivre au livre.

Dans le doute, rangez un `String` dans la structure. Elle possède alors son texte et la question disparaît. On garde une référence quand la copie coûterait vraiment cher.

## La durée 'static

`'static` désigne ce qui vit pendant tout le programme, comme un texte entre guillemets écrit dans le code. Si un message d'erreur vous propose `'static`, ce n'est presque jamais la bonne réponse : cherchez plutôt qui devrait posséder la valeur.

## À vous de jouer

@inclure exercice

@exercice durees-de-vie

## À retenir

1. Une référence ne survit pas à ce qu'elle montre.
2. `'a` relie la réponse aux entrées, sans rien prolonger.
3. Avec une seule entrée prêtée, on ne l'écrit pas.
4. Une structure qui possède ses valeurs est plus simple.
