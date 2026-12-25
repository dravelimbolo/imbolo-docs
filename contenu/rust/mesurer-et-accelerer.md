+++
titre = "Mesurer et accélérer"
resume = "Trouver ce qui est vraiment lent avant de changer quoi que ce soit."
minutes = 40
+++

## D'abord le chronomètre

> **Dans la vie.** Votre trajet dure une heure. Vous achetez des chaussures de course pour gagner du temps sur les deux minutes à pied jusqu'au bus. Le bus, lui, met 58 minutes. Avant de courir, il faut chronométrer chaque étape.

L'intuition se trompe souvent sur ce qui est lent. La règle tient en une phrase : mesurer, changer une seule chose, mesurer de nouveau.

```schema
La boucle de l'accélération
Mesurer : quelle partie prend le temps ?
Changer : une seule chose
Mesurer : est-ce mieux, et de combien ?
Garder ou annuler : un code compliqué sans gain ne vaut rien
```

## Le mode release

La première accélération est gratuite. `cargo run` prépare une version facile à examiner. `--release` demande au compilateur de tout optimiser :

```bash
cargo run --release
```

L'écart est souvent de dix fois ou plus. Ne mesurez jamais sans ce mode : vous chercheriez au mauvais endroit.

## Chronométrer un passage

@code mesurer-et-accelerer/examples/chrono

La durée part dans `eprintln!`, le canal des messages techniques, et change à chaque essai. C'est pour cela qu'elle n'apparaît pas ci-dessus. Lancez l'exemple chez vous, avec et sans `--release` :

```bash
cargo run --release -p mesurer-et-accelerer --example chrono
```

`black_box` empêche le compilateur de deviner la réponse d'avance et de supprimer le travail.

Mesurez plusieurs fois : l'ordinateur fait autre chose en même temps. Pour des comparaisons sérieuses, la bibliothèque `criterion` répète les essais et calcule la marge d'erreur. Pour savoir quelle fonction prend le temps dans tout un programme, on emploie un profileur, comme `cargo flamegraph`.

## Le plus gros gain : moins de travail

Comptons les comparaisons nécessaires pour chercher un nom :

@code mesurer-et-accelerer/examples/recherche

> **Dans la vie.** Chercher un mot dans un dictionnaire page par page, ou l'ouvrir au milieu et choisir le bon côté. Une meilleure lampe n'y changera rien, une meilleure méthode oui.

| Taille | Une par une | En coupant en deux |
|---|---|---|
| 1 000 | 1 000 | Environ 10 |
| 1 000 000 | 1 000 000 | Environ 20 |

Une boucle dans une boucle est le suspect habituel : mille éléments font un million de tours. Une table ou un ensemble, `HashMap` ou `HashSet`, remplace souvent la boucle intérieure.

## Ensuite, les petites économies

| Vous voyez | Essayez |
|---|---|
| `.clone()` dans une boucle | Prêter avec `&` |
| Un `Vec` qui grandit jusqu'à une taille connue | `Vec::with_capacity(taille)` |
| Une liste fabriquée pour être aussitôt parcourue | Garder l'itérateur, sans `collect` |
| Des écritures une par une dans un fichier | `BufWriter` |

Ces changements ne valent la peine que là où la mesure montre du temps perdu. Ailleurs, gardez le code le plus lisible.

## À vous de jouer

@inclure exercice

Une fonction naïve compare chaque nombre à tous les autres. Le dernier test lui donne 200 000 nombres : elle ferait vingt milliards de comparaisons.

@exercice mesurer-et-accelerer

## À retenir

1. Mesurez avant de changer, et toujours avec `--release`.
2. Une meilleure méthode bat toutes les petites économies.
3. Méfiez-vous d'une boucle dans une boucle.
4. Annulez une complication qui n'apporte rien.
