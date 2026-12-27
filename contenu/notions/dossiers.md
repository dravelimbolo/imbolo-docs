+++
titre = "Les dossiers et le fichier fw.toml"
resume = "Savoir où écrire, où ne pas toucher, et lire la carte d'identité du projet."
minutes = 20
+++

## À chacun sa pièce

> **Dans la vie.** Dans une maison, on ne cuisine pas dans la salle de bains. Personne ne l'interdit vraiment, mais au bout d'un mois plus rien ne se retrouve.

```text dossier
bibliotheque/
  app/          le démarrage et les tests de toute l'application
  modules/      votre métier, un dossier par sujet
  contracts/    ce qu'un module montre aux autres
  interface/    le cadre des pages, les composants, les styles
  generated/    le branchement (câblage), écrit par fw
  .fw/          la mémoire de fw
  fw.toml       la carte d'identité du projet
```

Prenons une demande concrète : « afficher le nombre de pages d'un livre ». Le nombre appartient au livre, donc à `modules/catalogue`. Sa couleur appartient à toute l'application, donc à `interface`. Si vous hésitez entre les deux, demandez-vous : « un autre sujet en aura-t-il besoin ? » Oui, `interface`. Non, le module.

`contracts` contient déjà celui des comptes. `client` s'ajoute si vous demandez un client séparé.

| Dossier | Qui écrit ? | Vous y allez pour |
|---|---|---|
| `modules` | Vous | Une règle, une requête, une page d'un sujet |
| `interface` | Vous | Une page générale, une couleur, un composant |
| `contracts` | Vous | Faire parler deux modules |
| `app` | Vous | Un test qui traverse toute l'application |
| `generated`, `.fw` | `fw` | Rien : on ne modifie pas |
| `interface/templates/generated` | `fw` | Rien : c'est le menu |

La leçon suivante, [Les fichiers de chaque type de projet](/notions/arborescences/), détaille chaque fichier.

## Dans un module

Un module est une petite application complète sur un seul sujet. Créons le premier, avec ses auteurs :

```bash execute
fw generate resource Auteur nom:text naissance:date? --module catalogue
fw migrate
ls modules/catalogue/src
```

```text attendu
adapters
application
domain
lib.rs
```

```schema
Les couches de modules/catalogue/src
domain : les règles du métier, sans web ni base
application : les actions possibles, dans l'ordre
adapters/http : les adresses et les pages
adapters/persistence : la table et ses requêtes
```

Le sens des flèches compte. `adapters` connaît `application`, qui connaît `domain`. Jamais l'inverse : une règle comme « un livre a au moins une page » ne doit pas savoir qu'il existe un navigateur ou une base. Vous pouvez donc la tester en un instant, et la garder si tout le reste change. `fw check` surveille ce sens à votre place.

> **Dans la vie.** Une recette (`domain`) reste la même dans une cuisine à gaz ou électrique. Le cuisinier (`application`) la suit. Le four et le frigo (`adapters`) peuvent changer.

| Dossier | Son nom français | Contient |
|---|---|---|
| `domain` | Le **domaine** | Les règles |
| `application` | Les **cas d'usage** | Les actions |
| `adapters` | Les **adaptateurs** | Ce qui touche au dehors |

Vous cherchez où écrire ? Posez-vous une question :

| Ma phrase | Le dossier |
|---|---|
| « Un livre a au moins une page » | `domain` |
| « On vérifie l'auteur, puis on enregistre » | `application` |
| « À cette adresse, seulement les admins » | `adapters/http` |
| « Les livres les plus longs d'abord » | `adapters/persistence` |

## fw.toml, la carte d'identité

```bash execute
cat fw.toml
```

```text attendu
code = "hexagonal"
deploiement = "monolithe-modulaire"
clients = ["serveur"]
resources = ["auteur"]
```

Ce fichier se lit comme une fiche. Un titre entre crochets, comme `[architecture]`, ouvre une rubrique. En dessous, chaque ligne donne un nom, le signe `=` et une valeur. Un texte est entre guillemets, une liste entre crochets. Dans le tableau, `architecture.code` veut dire « la ligne `code` de la rubrique `[architecture]` ».

| Réglage | Ce qu'il dit | Valeurs |
|---|---|---|
| `schema` | La version de ce fichier | `1` |
| `langues` | Les langues du site, au début du fichier | `["fr", "en"]` |
| `architecture.code` | L'organisation d'un module | `n-tiers`, `hexagonal` |
| `architecture.deploiement` | Le découpage en programmes | `monolithe`, `monolithe-modulaire`, `evenementiel`, `microservices` |
| `defaults.database` | La base des nouveaux modules | `sqlite`, `postgres`, `mysql` |
| `interface.clients` | Les écrans | `serveur`, `react`, `vue`, `angular` |
| `interface.theme` | L'apparence | `riviere`, `neutre`, `registre`, `galet`, `bootstrap`, `material`, `tailwind` |
| `interface.gabarits` | La syntaxe des nouvelles pages | `askama`, `vue` |
| `interface.fuseau` | L'heure affichée | Par exemple `Europe/Paris` |
| `limits` | La taille maximale d'un fichier et d'une fonction | Nombres |
| `modules.<nom>.database` | La base de ce module | Comme plus haut |
| `modules.<nom>.depend_de` | Les modules dont il se sert | Liste de noms |
| `modules.<nom>.ecoute` | Les modules dont il suit les annonces | Liste de noms |
| `modules.<nom>.resources` | Ses ressources, tenues à jour par `fw` | Liste de noms |
| `modules.<nom>.execution` | Dans l'application, ou à part | `local`, `service` |
| `modules.<nom>.transactions` | Une décision prise pendant une évolution | `saga` |

Après un changement à la main, lancez `fw generate wiring` : le branchement est réécrit d'après cette carte.

## L'erreur classique : la faute de frappe

Écrivez `databse = "sqlite"` et la commande suivante s'arrête en nommant le champ inconnu. C'est voulu : un réglage mal écrit et ignoré en silence ferait chercher pendant des heures.

```bash execute
cp fw.toml ../sauvegarde.toml
sed -i 's/^database = "sqlite"$/databse = "sqlite"/' fw.toml
fw generate wiring > ../refus.txt 2>&1 && exit 1 || cat ../refus.txt
cp ../sauvegarde.toml fw.toml
```

```text attendu
databse
```

## Exercice : ranger quatre phrases

Dans quel dossier écrivez-vous chacune ?

1. Le bouton principal devient bleu.
2. Un nom d'auteur ne peut pas être « Anonyme ».
3. Le module `prets` a besoin du module `catalogue`.
4. Ouvrir la liste des auteurs à tout le monde.

<details>
<summary>Voir la solution</summary>

1. `interface/styles/tokens.css`, où sont toutes les couleurs.
2. `modules/catalogue/src/domain/auteur.rs`, c'est une règle du métier.
3. `fw.toml`, avec `depend_de = ["catalogue"]`, puis `fw generate wiring`.
4. `modules/catalogue/src/adapters/http/auteur.rs`, la règle `READ`.

</details>

```bash execute
git add --all
git commit --quiet --message "Ajouter les auteurs"
```

## À retenir

1. Le métier va dans `modules`, l'apparence dans `interface`.
2. `generated` et `.fw` appartiennent à `fw`.
3. `fw.toml` décrit le projet, `fw generate wiring` l'applique.
