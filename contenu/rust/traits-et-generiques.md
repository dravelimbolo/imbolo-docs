+++
titre = "Traits et types génériques"
resume = "Décrire ce qu'un type sait faire, puis écrire une fonction qui marche pour tous ceux qui savent le faire."
minutes = 40
+++

## Une compétence, pas une identité

> **Dans la vie.** Une offre d'emploi demande « permis de conduire ». Peu importe que la personne soit pâtissière ou musicienne : si elle sait conduire, elle convient. Un **trait** est cette compétence, écrite noir sur blanc.

@code traits-et-generiques/examples/decrire

`trait Decrire` liste les gestes attendus. `impl Decrire for Livre` prouve que `Livre` sait les faire.

## Un geste fourni d'avance

Un trait peut donner une version toute faite d'un geste. Chaque type la garde ou écrit la sienne.

@code traits-et-generiques/examples/par_defaut

`Livre` écrit seulement `prix`. Il reçoit `prix_affiche` sans effort.

## Une fonction pour plusieurs types

Voici une fonction qui trouve le plus grand élément d'une liste, quel que soit son type :

@code traits-et-generiques/examples/plus_grand

`T` est un type à choisir plus tard. `T: PartialOrd` pose une condition : « n'importe quel type, à condition qu'on sache le comparer ». On appelle cela un type **générique**.

> **Dans la vie.** Un moule à gâteau ne dit pas quelle pâte y mettre. Mais il précise « supporte 200 degrés » : toutes les matières ne conviennent pas.

Sans la condition, Rust refuse, car il ne sait pas comparer deux choses inconnues :

@erreur traits-et-generiques/erreurs/E0369

L'aide propose exactement ce qui manque : `consider restricting type parameter T with trait PartialOrd`.

## Des types différents dans la même liste

Une liste ne contient qu'un type. Avec `Box<dyn Trait>`, elle contient « des choses qui savent faire ce geste » :

@code traits-et-generiques/examples/vitrine

| Écriture | Le type est choisi | À employer |
|---|---|---|
| `fn f<T: Decrire>(x: &T)` | À la compilation, une version par type | Le plus souvent |
| `fn f(x: &impl Decrire)` | Pareil, en plus court | Fonctions simples |
| `Box<dyn Decrire>` | Pendant l'exécution | Types différents dans une même liste |

## Les traits que vous utilisez déjà

| Trait | Ce qu'il permet | Souvent obtenu par |
|---|---|---|
| `Debug` | `{:?}` | `#[derive(Debug)]` |
| `Display` | `{}` | Écrit à la main |
| `Clone` | `.clone()` | `#[derive(Clone)]` |
| `PartialEq` | `==` | `#[derive(PartialEq)]` |
| `Default` | Une valeur de départ | `#[derive(Default)]` |

`derive` demande au compilateur d'écrire le bloc `impl` à votre place.

## À vous de jouer

@inclure exercice

@exercice traits-et-generiques

## À retenir

1. Un trait décrit une compétence, `impl` prouve qu'un type l'a.
2. Un type générique `T` se remplace par n'importe quel type qui remplit la condition.
3. `dyn` mélange plusieurs types derrière le même trait.
4. `derive` écrit les traits courants.
