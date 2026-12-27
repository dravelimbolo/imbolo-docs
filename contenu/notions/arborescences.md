+++
titre = "Les fichiers de chaque type de projet"
resume = "Ouvrir n'importe quel projet Imbolo et savoir ce que contient chaque dossier, fichier par fichier."
minutes = 30
+++

## Lire une arborescence

Une **arborescence** est le plan des dossiers et des fichiers d'un projet. Un nom décalé vers la droite est rangé dans celui du dessus.

> **Dans la vie.** C'est le plan affiché à l'entrée d'un hôpital. Personne ne l'apprend par cœur. On le lit pour trouver la bonne porte.

La leçon [Les dossiers et le fichier fw.toml](/notions/dossiers/) présente les grandes pièces. Celle-ci ouvre tous les tiroirs, pour cinq projets :

| Projet | Ce qui le distingue |
|---|---|
| Hexagonal, monolithe modulaire | Le choix conseillé, celui de ce parcours |
| N-tiers, monolithe | Le plus court |
| Avec un client React | Un dossier `client` en plus |
| Avec un module en service | Un deuxième programme dans `generated` |
| La boutique témoin | Un projet complet, terminé |

Une règle vaut pour tous : ce qui est dans `generated` et `.fw` est écrit par `fw`. Le reste est à vous.

## Le projet conseillé, en entier

Voici un projet neuf avec une ressource `Produit` dans un module `catalogue`.

### À la racine

```text dossier
ma-boutique/
├── Cargo.toml        la liste des paquets Rust du projet
├── fw.toml           la carte d'identité : architecture, bases, modules
├── deny.toml         les règles de l'audit des dépendances
├── README.md         le mode d'emploi, à compléter
├── .gitignore        ce que Git ne garde pas : bases, secrets, messages
├── .fw/              la mémoire de fw
├── app/              le démarrage et les tests
├── contracts/        ce qu'un module montre aux autres
├── deploiement/      la mise en ligne
├── generated/        le branchement
├── interface/        l'apparence commune
└── modules/          votre métier
```

Après `fw migrate`, un fichier `.sqlite` apparaît par module : ce sont ses données. Après la première compilation, `target` contient le résultat du travail de Rust. On peut l'effacer sans risque, il revient tout seul.

### Le module, là où vous travaillez

```text dossier
modules/catalogue/
├── Cargo.toml                 les paquets dont ce module a besoin
├── askama.toml                où trouver ses gabarits
├── src/
│   ├── lib.rs                 l'entrée du module
│   ├── resources.rs           la liste de ses ressources, écrite par fw
│   ├── domain/
│   │   └── produit.rs         les champs et les règles d'un produit
│   ├── application/
│   │   └── produit.rs         les actions : créer, modifier, supprimer
│   └── adapters/
│       ├── http/
│       │   ├── produit.rs         les adresses de l'API et qui y a droit
│       │   └── produit_pages.rs   les adresses des pages
│       └── persistence/
│           └── produit.rs     la table et ses requêtes
└── templates/produit/
    ├── liste.html             tous les produits
    ├── fiche.html             un seul produit
    ├── formulaire.html        ajouter et modifier
    └── suppression.html       demander une confirmation
```

Le même nom, `produit.rs`, revient dans chaque couche. C'est voulu : pour suivre une idée, on descend d'un étage sans chercher.

| Je veux | J'ouvre | Leçon |
|---|---|---|
| Ajouter une règle, comme un prix positif | `domain/produit.rs` | [Le modèle](/notions/modele/) |
| Faire une vérification avant d'enregistrer | `application/produit.rs` | [Le service](/notions/service/) |
| Changer qui a le droit de lire | `adapters/http/produit.rs` | [Le contrôleur](/notions/controleur/) |
| Écrire une requête | `adapters/persistence/produit.rs` | [Le repository](/notions/repository/) |
| Changer ce que montre la page | `templates/produit/fiche.html` | [Les gabarits](/notions/gabarits/) |

Dans votre projet, le fichier `mod.rs` de chaque dossier est aussi présent. Il dit seulement à Rust quels fichiers lire.

### Les comptes

```text dossier
modules/auth/
├── src/
│   ├── lib.rs             vos choix : inscription ouverte, durées, journal
│   ├── permissions.rs     la liste des droits, écrite par fw
│   ├── pages.rs           les pages de connexion et de compte
│   └── pages/             sécurité, préférences, messages, connexion externe
└── templates/             leurs gabarits
```

Vous y trouverez peu de code. Les parties sensibles, comme les mots de passe, sont dans le paquet `imbolo-auth`. Une correction de sécurité arrive donc par une mise à jour, sans toucher à vos fichiers.

### L'apparence

```text dossier
interface/
├── src/
│   ├── lib.rs                 l'accueil, les erreurs, les styles réunis
│   ├── administration.rs      icônes et colonnes de l'administration
│   ├── bienvenue.rs           la page de bienvenue, à retirer un jour
│   ├── theme.rs               les images du thème
│   └── project.rs             les choix du projet, écrit par fw
├── styles/
│   ├── tokens.css             les couleurs, les tailles, les espaces
│   ├── base.css               les réglages de toutes les pages
│   ├── composants.css         boutons, champs, tableaux
│   └── theme.css              ce que le thème ajoute
├── scripts/                   deux petits scripts : copier et saisir
├── templates/
│   ├── gabarits/page.html     le cadre commun : en-tête, menu, pied
│   ├── composants.html        les morceaux réutilisables
│   ├── accueil.html           la première page
│   ├── erreur.html            la page des erreurs
│   └── generated/             le menu, écrit par fw
└── tests/contrastes.rs        vérifie que les textes restent lisibles
```

### Le démarrage, les contrats, le branchement et la mise en ligne

```text dossier
app/
├── src/main.rs                quelques lignes : démarrer
└── tests/                     un fichier de tests par sujet
contracts/auth/src/lib.rs      ce que les comptes disent aux autres modules
generated/
├── wiring/src/lib.rs          branche chaque module à l'application
├── wiring/src/administration.rs   décrit vos ressources à l'administration
└── migrate/src/main.rs        prépare les bases, pour fw migrate
.fw/generated.toml             l'empreinte de chaque fichier écrit par fw
deploiement/
├── Dockerfile                 la recette de l'image
├── Dockerfile.dockerignore    ce que l'image n'emporte pas
├── compose.yaml               les programmes à lancer ensemble
└── .env.example               les réglages à copier dans .env
```

> **Dans la vie.** `.fw/generated.toml` est la photo de l'état des lieux. En comparant avec la photo, `fw` voit si vous avez changé quelque chose, et n'efface pas votre travail.

## Le projet N-tiers

Un seul programme, des noms plus courants, moins de dossiers. Créons-en un à côté du nôtre pour comparer :

```bash execute
cd ..
fw new petite-liste --no-input --no-git --code n-tiers --deploiement monolithe
cd petite-liste
fw generate resource Tache titre:text --module listes
ls modules/listes/src
cd ../bibliotheque
```

```text attendu
controllers
lib.rs
models
repositories
resources.rs
services
```

```text dossier
modules/listes/src/
├── models/tache.rs                les champs et les règles
├── services/tache.rs              les actions
├── controllers/tache.rs           les adresses de l'API
├── controllers/tache_pages.rs     les adresses des pages
└── repositories/tache.rs          la table et ses requêtes
```

Tout le reste du projet est rangé comme dans le premier.

| Hexagonal | N-tiers | Même rôle |
|---|---|---|
| `domain` | `models` | Ce qu'est une tâche |
| `application` | `services` | Ce que l'on fait avec |
| `adapters/http` | `controllers` | Par où on entre |
| `adapters/persistence` | `repositories` | Où c'est rangé |

La différence n'est pas dans les noms. En hexagonal, `domain` ne connaît rien d'autre que lui-même.

## Le projet avec un client React

Ici, le navigateur reçoit une application React, qui parle à votre API. Un dossier `client` s'ajoute.

```bash
fw new ma-boutique --interface react
cd ma-boutique
fw add auth
fw generate resource Produit nom:text prix:int --module catalogue
```

La troisième ligne compte : un projet React démarre sans comptes, et une ressource est protégée par défaut.

```text dossier
client/
├── package.json               les paquets JavaScript et les commandes
├── vite.config.ts             le serveur de développement
├── index.html                 la page qui charge React
├── openapi.json               la description de l'API, écrite par fw generate client
└── src/
    ├── main.tsx               le démarrage
    ├── app/                   cadre, menu, adresses, session
    ├── api/                   les appels au serveur, les dates, les langues
    ├── pages/
    │   ├── Accueil.tsx        la première page
    │   ├── auth/              connexion et mot de passe
    │   └── catalogue/produits/    liste, fiche, formulaire, suppression
    ├── ui/                    boutons, champs, tableaux
    ├── generated/             réglages et écrans connus, écrits par fw
    └── test/                  outils des tests
```

Le module Rust n'a plus de dossier `templates` : les pages sont dans `client`. Ses autres couches sont identiques.

> **Dans la vie.** La cuisine n'a pas changé. Seule la salle a été confiée à un autre décorateur, et `openapi.json` est la carte qu'ils se partagent.

Avec Vue ou Angular, le dossier s'appelle aussi `client` et remplit le même rôle. La leçon [Les clients React, Vue et Angular](/notions/clients/) les compare.

## Le projet avec un module en service

Le module `prets` a maintenant son propre programme. Voici tout ce qui est nouveau :

```text dossier
generated/
├── prets-service/
│   └── src/
│       ├── main.rs            démarre le module prets, tout seul
│       └── auth_client.rs     pose ses questions aux comptes par le réseau
├── issue-certificates/
│   └── src/main.rs            fabrique les certificats des programmes
└── wiring/src/
    └── auth_server.rs         répond aux questions sur les comptes
```

Trois autres fichiers changent : `fw.toml` note `execution = "service"`, `deploiement/compose.yaml` lance un programme de plus et `deploiement/Dockerfile` le construit.

Et `modules/prets` ? **Aucun fichier n'y bouge.** C'est toute l'idée : un `_client` pose la question, un `_server` y répond, et le module croit toujours parler à son voisin de bureau.

La leçon [Évoluer et partager un module](/notions/evoluer/) le fait pour de vrai, puis revient en arrière.

## Un projet terminé : la boutique témoin

Le dépôt d'Imbolo contient une [boutique complète]({{imbolo}}/tree/v{{version}}/examples/boutique). Elle part d'un projet neuf, puis ajoute la vente à la main. Voici les fichiers qui la rendent différente :

```text dossier
boutique/
├── contracts/catalogue/src/lib.rs     lire, réserver et rendre un article
├── modules/catalogue/
│   ├── images/                        les photos des six objets
│   └── src/
│       ├── demo.rs                    les exemples ajoutés par fw demo
│       ├── application/reservation.rs         mettre un objet de côté
│       └── adapters/persistence/reservation.rs    baisser le stock
├── modules/commandes/
│   ├── src/application/purchase.rs    une commande, étape par étape
│   ├── src/adapters/http/purchase_pages.rs    acheter depuis une page
│   └── templates/achat/               le reçu et le refus
├── interface/styles/boutique.css      l'apparence de la vitrine
└── app/tests/achats.rs                douze achats en même temps
```

Lisez-la dans cet ordre : le contrat, la commande, puis la réservation. Vous suivrez une vente du clic jusqu'à la base.

## L'erreur classique : corriger dans generated

Le menu ne vous plaît pas, vous ouvrez `interface/templates/generated/navigation.html` et vous changez un mot. À la commande suivante, `fw` voit une empreinte différente et s'arrête.

| Vous vouliez changer | Changez plutôt |
|---|---|
| Un nom dans le menu | Le libellé de la ressource, avec `--label` |
| Le branchement d'un module | `fw.toml`, puis `fw generate wiring` |
| Un droit | La règle dans `adapters/http` |
| Une colonne de l'administration | `interface/src/administration.rs` |

## Exercice : trouver la porte

Quel fichier ouvrez-vous ?

1. Le vert du site doit devenir bleu.
2. Le prix d'un produit ne peut pas dépasser 10 000.
3. La liste des produits doit montrer les plus chers d'abord.
4. Dans un projet N-tiers, l'adresse des tâches doit être ouverte à tous.
5. Le programme `prets-service` ne démarre plus. Est-ce à vous de corriger son `main.rs` ?

<details>
<summary>Voir la solution</summary>

1. `interface/styles/tokens.css`.
2. `modules/catalogue/src/domain/produit.rs` : c'est une règle.
3. `modules/catalogue/src/adapters/persistence/produit.rs` : c'est une requête.
4. `modules/listes/src/controllers/tache.rs`.
5. Non, il est dans `generated`. Cherchez d'abord dans `fw.toml` et dans les réglages, puis lancez `fw doctor`.

</details>

## À retenir

1. `modules` contient le métier, `interface` l'apparence, `generated` le branchement.
2. D'un type de projet à l'autre, seuls quelques dossiers changent.
3. Un même nom de fichier traverse les couches : suivez-le de haut en bas.
