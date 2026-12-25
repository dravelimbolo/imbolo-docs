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
fw add : ajouter une grande fonction, comme les comptes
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
| `--interface` | `serveur`, `react`, `vue`, `angular`, `aucun` | Aucun écran |
| `--database` | `sqlite`, `postgres`, `mysql` | `sqlite` |
| `--theme` | `neutre`, `registre`, `galet`, `bootstrap`, `material`, `tailwind` | `neutre` |
| `--gabarits` | `askama`, `vue` | `askama` |
| `--code`, `--deploiement` | Voir [les architectures](/notions/architectures/) | Conseillés selon vos réponses |
| `--no-input` | Ne pose aucune question | |
| `--no-git` | Ne crée pas de dépôt Git | Un dépôt est créé |

`--runtime` sert seulement à ceux qui modifient Imbolo lui-même : il désigne une copie du framework sur la machine.

Deux options reviennent ailleurs. `--project ../autre` travaille dans un autre dossier sans s'y déplacer. `fw serve --port 3001` change de port, si 3000 est déjà pris.

## Ajouter une fonction

| Commande | Résultat | Leçon |
|---|---|---|
| `fw add auth` | Comptes, sessions, rôles | [Les comptes](/notions/comptes/) |
| `fw add mail` | Messages, adresse confirmée, mot de passe oublié | [Les messages](/notions/messages/) |
| `fw add dashboard` | Une page avec une carte par ressource | Ci-dessous |
| `fw add websocket` | Notifications en direct | [Les notifications](/notions/notifications/) |
| `fw add react`, `vue`, `angular` | Un client séparé | [Les clients](/notions/clients/) |
| `fw add module` | Un module venu d'un autre projet, montré avant d'être installé | [Évoluer](/notions/evoluer/) |

La bibliothèque a des lecteurs. Ajoutons les comptes, puis préparons la base :

```bash execute
fw add auth
fw migrate
```

```text attendu
migration(s) appliquée(s)
```

## Un tableau de bord

```bash execute
fw add dashboard
```

La page `/tableau-de-bord` montre une carte par ressource, avec son nombre de fiches. Elle est vide pour l'instant : notre bibliothèque n'a pas encore de livres. Chaque ressource créée plus tard s'y ajoutera seule.

> **Dans la vie.** Le tableau de bord d'une voiture ne fait pas avancer. Il montre l'essentiel d'un coup d'œil.

Une personne n'y voit que ce qu'elle a le droit de lire. La page se modifie dans `interface/templates/tableau_de_bord.html`.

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
