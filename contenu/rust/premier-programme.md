+++
titre = "Écrire un premier programme"
resume = "Installer Rust, créer un projet et faire parler l'ordinateur."
minutes = 20
+++

## Un programme, c'est une recette

Un ordinateur ne devine rien. Il suit des instructions, dans l'ordre, sans en sauter une seule.

> **Dans la vie.** Une recette de thé dit : faire bouillir l'eau, verser, attendre. Donnez-la à quelqu'un qui n'a jamais vu de thé : il réussira, si chaque étape est écrite. Votre programme est la recette, l'ordinateur est cette personne.

Mais l'ordinateur ne lit pas le français, ni même Rust. Un outil traduit votre recette dans sa langue : le **compilateur**. En Rust, il s'appelle `rustc`.

```schema
Du texte que vous écrivez au programme qui s'exécute
Votre code : un fichier texte qui finit par .rs
Le compilateur : relit tout, puis traduit
Le programme : un fichier que l'ordinateur sait exécuter
```

Le compilateur relit tout avant de traduire. S'il trouve une erreur, il s'arrête et explique où. C'est comme un relecteur qui refuse d'imprimer un livre avec une page manquante : agaçant sur le moment, précieux ensuite.

## Installer Rust

Rust a besoin d'un **éditeur de liens** : l'outil qui assemble les morceaux traduits en un seul programme. Selon votre système, il faut parfois l'installer d'abord.

| Système | Avant d'installer Rust |
|---|---|
| Ubuntu, Debian | `sudo apt install build-essential curl git` |
| Fedora | `sudo dnf install gcc curl git` |
| macOS | `xcode-select --install` |
| Windows | Rien : l'installateur de Rust propose les outils Visual Studio C++, acceptez-les |

Ensuite, sur Linux et macOS, ouvrez un terminal et lancez la commande donnée sur la [page officielle d'installation](https://www.rust-lang.org/fr/tools/install). Sur Windows, téléchargez l'installateur proposé sur cette même page.

Fermez puis rouvrez le terminal. Vérifiez :

```bash
cargo --version
```

Un numéro de version s'affiche : tout est prêt. Si le terminal répond que la commande est introuvable, il n'a pas été rouvert ou l'installation n'est pas terminée. Plus tard, un message « linker `cc` not found » voudra dire que l'éditeur de liens manque : revenez au tableau.

| Outil | Son rôle | Dans une cuisine |
|---|---|---|
| `rustc` | Traduit le code | Le four |
| `cargo` | Crée le projet, appelle `rustc`, lance le programme | Le chef qui organise tout |
| `rustup` | Installe et met à jour les deux autres | Le livreur de matériel |

Vous parlerez presque toujours à `cargo`.

## Créer un projet

```bash execute
cargo new bonjour
cd bonjour
```

`cargo` prépare un dossier avec deux fichiers importants :

```text dossier
bonjour
├── Cargo.toml     la fiche du projet : son nom, sa version
└── src
    └── main.rs    votre code
```

Lancez-le :

```bash execute
cargo run
```

La phrase `Hello, world!` apparaît. `cargo` a écrit ce petit programme pour vous.

## Lire le programme

Ouvrez `src/main.rs` avec un éditeur de texte et remplacez tout son contenu :

@code premier-programme/examples/bonjour

Chaque morceau a un rôle :

1. `fn main()` annonce la partie principale. Le programme commence toujours là, comme une recette commence à l'étape 1.
2. Les accolades `{` et `}` marquent le début et la fin de cette partie.
3. `println!` affiche une ligne. Le point d'exclamation fait partie du nom.
4. Les guillemets entourent le texte à afficher.
5. Le point-virgule termine l'instruction, comme un point termine une phrase.

Relancez `cargo run` pour voir le résultat.

## Plusieurs étapes, un seul ordre

Les instructions s'exécutent de haut en bas :

@code premier-programme/examples/recette

Inversez deux lignes et relancez : l'ordre affiché change aussi.

## Quand le compilateur refuse

Retirez un guillemet, puis lancez `cargo run`. Un message en anglais apparaît, avec un numéro de ligne. Lisez-le dans cet ordre :

1. La première ligne, qui commence par `error`, dit ce qui ne va pas.
2. La ligne avec une flèche `-->` donne le fichier, puis la ligne.
3. Les lignes `help`, quand elles existent, proposent une correction.

Une erreur n'abîme rien. Remettez le guillemet et relancez.

## Exercice

Écrivez un programme qui affiche votre recette préférée : son titre, puis au moins trois étapes. Chaque ligne demande son propre `println!`.

<details>
<summary>Voir une solution</summary>

La recette du thé, plus haut, est une bonne réponse. La vôtre est juste si `cargo run` affiche toutes vos lignes dans le bon ordre.

</details>

## À retenir

1. Un programme est une suite d'instructions suivies dans l'ordre.
2. Le compilateur relit et traduit le code avant de le lancer.
3. `cargo new` crée un projet, `cargo run` le lance.
4. Une erreur du compilateur indique le fichier, la ligne et souvent la solution.
