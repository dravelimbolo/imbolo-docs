+++
titre = "Toutes les commandes de fw"
resume = "Savoir quelle commande lancer, à quel moment, et ce qu'elle a le droit de changer."
minutes = 20
+++

## Un assistant qui n'écrase rien

> **Dans la vie.** Un bon assistant prépare les dossiers et range les formulaires. Il ne rature jamais une page que vous avez écrite.

`fw` suit cette règle partout. S'il doit changer un fichier que vous avez modifié, il s'arrête **avant** d'écrire quoi que ce soit et le nomme.

Partout, `--help` explique une commande : `fw generate resource --help`.

## Chaque commande, au bon moment

```schema
La journée d'un projet
fw new : créer le projet, une seule fois
fw add : ajouter une grande fonction, comme les messages
fw generate : créer une ressource ou mettre à jour le branchement
fw migrate : préparer la base de données
fw serve : travailler, avec relance automatique
fw check : tout vérifier avant de partager
```

| Commande | Ce qu'elle fait | Quand |
|---|---|---|
| `fw new <nom>` | Crée un projet | Au début |
| `fw explain <nom>` | Explique une architecture ou une interface | Avant de choisir |
| `fw serve` | Lance l'application et la relance à chaque changement | Tous les jours |
| `fw add <fonction>` | Ajoute une fonction complète | Quand le besoin arrive |
| `fw generate resource` | Crée une ressource : table, règles, API, pages, tests | Pour chaque chose à gérer |
| `fw generate wiring` | Rebranche les modules d'après `fw.toml` | Après un changement de `fw.toml` ou d'une règle d'accès |
| `fw generate client` | Met à jour les types du client séparé | Après un changement de l'API |
| `fw generate demo` | Écrit des exemples à adapter | Pour ne pas travailler sur une page vide |
| `fw demo` | Met ces exemples dans la base | Sur votre machine |
| `fw migrate` | Applique les changements de table | Après une nouvelle ressource |
| `fw superuser` | Crée un administrateur | Une fois, au début |
| `fw theme` | Change l'apparence | Quand vous voulez |
| `fw check` | Contrôle format, architecture, traductions, audit, lint, tests | Avant chaque partage |
| `fw doctor` | Cherche ce qui manque dans le projet et sur la machine | Quand rien ne marche |
| `fw openapi` | Écrit la description de l'API dans un fichier | Pour un partenaire |
| `fw sbom` | Écrit la liste des bibliothèques employées | Pour un audit |
| `fw evolve` | Change l'architecture du projet | Quand il a grandi |

## Créer un projet, à sa façon

`fw new` pose quelques questions. On peut aussi répondre d'avance :

| Option | Choix | Sans elle |
|---|---|---|
| `--interface` | `serveur`, `react`, `vue`, `angular`, `aucun` | `serveur` : des pages, des comptes et l'administration |
| `--no-auth` | Retire les comptes et l'administration | Ils sont fournis |
| `--database` | `sqlite`, `postgres`, `mysql` | `sqlite` |
| `--theme` | `riviere`, `neutre`, `registre`, `galet`, `bootstrap`, `material`, `tailwind` | `riviere` |
| `--gabarits` | `askama`, `vue` | `askama` |
| `--code`, `--deploiement` | Voir [les architectures](/notions/architectures/) | Conseillés selon vos réponses |
| `--no-input` | Ne pose aucune question | |
| `--no-git` | Ne crée pas de dépôt Git | Un dépôt est créé |

`--runtime` sert seulement à ceux qui modifient Imbolo lui-même : il désigne une copie du framework sur la machine.

Deux options reviennent ailleurs. `--project ../autre` travaille dans un autre dossier sans s'y déplacer. `fw serve --port 3001` change de port, si 3000 est déjà pris.

### Lire une commande en entier

Voici une commande longue. Elle se lit de gauche à droite, comme une phrase :

```bash
fw new marche --interface react --database postgres --theme galet --no-input
```

| Morceau | Se dit |
|---|---|
| `fw` | Assistant, |
| `new marche` | crée un projet nommé `marche`, dans un dossier du même nom, |
| `--interface react` | avec un client React à côté de l'API, |
| `--database postgres` | une base PostgreSQL pour chaque module, |
| `--theme galet` | l'apparence `galet`, |
| `--no-input` | et ne me pose pas de question : prends le choix conseillé pour le reste. |

Un mot sans tiret est une action ou un nom. Un mot avec deux tirets est une option, suivie de sa valeur s'il en faut une. L'ordre des options ne change rien.

## Ajouter une fonction

| Commande | Résultat | Leçon |
|---|---|---|
| `fw add auth` | Comptes, sessions, droits. Déjà là dans un projet neuf | [Les comptes](/notions/comptes/) |
| `fw add admin` | L'espace d'administration. Déjà là dans un projet neuf | [L'administration](/notions/administration/) |
| `fw add mail` | Messages, adresse confirmée, mot de passe oublié | [Les messages](/notions/messages/) |
| `fw add dashboard` | Une page avec une carte par ressource | [Le tableau de bord](/notions/tableau-de-bord/) |
| `fw add websocket` | Notifications en direct | [Les notifications](/notions/notifications/) |
| `fw add react`, `vue`, `angular` | Un client séparé | [Les clients](/notions/clients/) |
| `fw add module` | Un module venu d'un autre projet, montré avant d'être installé | [Évoluer](/notions/evoluer/) |

La bibliothèque a des lecteurs. Leurs comptes sont déjà dans le projet, il reste à préparer la base :

```bash execute
fw migrate
```

```text attendu
migration(s) appliquée(s)
```

## Vérifier avant de partager

```bash execute
fw check --skip audit
```

```text attendu
Format        réussi
Architecture  réussi
Lint          réussi
Tests         réussi
```

| Contrôle | La question posée |
|---|---|
| `format` | Le code est-il présenté comme partout ? |
| `architecture` | Chaque couche reste-t-elle à sa place ? |
| `traductions` | Reste-t-il un texte non traduit ? |
| `audit` | Une bibliothèque a-t-elle une faille connue ? |
| `lint` | Rust voit-il une maladresse ? |
| `tests` | Tout marche-t-il encore ? |

`--only format,lint` choisit les contrôles, `--skip audit` en saute un. L'audit demande un outil de plus, `cargo-deny` : c'est pour cela qu'il est sauté ici. Ne le sautez pas pour une vraie application.

### Que faire quand un contrôle échoue ?

| Contrôle en échec | Premier geste |
|---|---|
| `format` | `cargo fmt --all`, qui corrige seul |
| `architecture` | Lire le fichier et la règle nommés, puis déplacer le code au bon étage |
| `traductions` | Ajouter la phrase nommée dans `traductions/en.toml` |
| `audit` | Mettre à jour la bibliothèque nommée avec `cargo update -p <nom>` |
| `lint` | Lire la ligne `help`, qui propose souvent la correction |
| `tests` | Relancer le seul test en échec, avec `cargo test <son nom>` |

Corrigez dans cet ordre. Un problème de format ou d'architecture se répare en une minute, et un test échoue parfois à cause du même oubli.

## Demander un diagnostic

```bash execute
fw doctor || true
```

Cette commande ne modifie rien. Elle dit ce qui va, ce qui manque, et quoi faire. C'est le premier réflexe quand un projet marchait hier et plus aujourd'hui.

## L'erreur classique : modifier un fichier généré

Les fichiers de `generated` appartiennent à `fw`. Si vous y touchez, la prochaine commande refuse de continuer et donne leur nom. Rien n'est perdu :

```bash
git restore generated
```

Puis faites votre changement au bon endroit : dans `modules`, dans `interface` ou dans `fw.toml`. La leçon suivante montre à qui appartient chaque dossier.

## Exercice : quelle commande ?

1. Un collègue vous donne un projet, et l'application refuse de démarrer.
2. Vous voulez gérer des adhérents.
3. Vous avez changé une dépendance entre deux modules dans `fw.toml`.
4. Vous allez envoyer votre travail.

<details>
<summary>Voir la solution</summary>

1. `fw doctor`, qui montre ce qui manque.
2. `fw generate resource Adherent …`, puis `fw migrate`.
3. `fw generate wiring`.
4. `fw check`.

</details>

```bash execute
git add --all
git commit --quiet --message "Ajouter les comptes"
```

## À retenir

1. `fw` n'écrase jamais un fichier que vous avez écrit.
2. `serve` pour travailler, `check` avant de partager, `doctor` quand rien ne va.
3. `--help` marche sur toutes les commandes.
