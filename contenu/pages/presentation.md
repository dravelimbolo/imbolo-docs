+++
titre = "Découvrir Imbolo"
resume = "Un framework Rust pour créer une application web simple aujourd'hui, et la faire grandir demain sans la réécrire."
+++

## Un framework, c'est quoi ?

Une application web a toujours besoin des mêmes pièces : des pages, des formulaires, des comptes, une base de données, des protections. Un **framework** fournit ces pièces déjà faites et déjà assemblées. Vous écrivez seulement ce qui rend votre projet unique.

> **Dans la vie.** Pour ouvrir un café, personne ne fabrique son four, sa caisse et ses serrures. On les reçoit prêts, et on se concentre sur la carte.

Imbolo est écrit en [Rust](/rust/), un langage qui refuse beaucoup d'erreurs avant même que l'application démarre. Sa commande s'appelle `fw`.

## Son idée : commencer simple, grandir sans réécrire

Au début d'un projet, on ne sait pas s'il restera petit. Choisir trop simple oblige souvent à tout refaire. Choisir trop compliqué ralentit dès le premier jour.

Avec Imbolo, l'organisation du projet est un choix que l'on peut changer. La commande `fw evolve` déplace le code, relance les mêmes tests avant et après, et ne garde le résultat que si tout réussit.

```schema
La vie d'un projet
Le premier jour : un seul programme, facile à lancer
Le projet grandit : des modules bien séparés
Un module déborde : il devient un programme à part
Finalement non : une commande revient en arrière
```

> **Dans la vie.** Votre café fait aussi des gâteaux, et la cuisine déborde. Vous ouvrez un atelier en face. Les recettes ne changent pas.

## Ce que vous choisissez

Chaque ligne se choisit séparément des autres.

| Choix | Possibilités |
|---|---|
| Le rangement du code | N-tiers ou hexagonal |
| Le découpage en programmes | Monolithe, monolithe modulaire, événementiel ou microservices |
| Les écrans | Pages du serveur, React, Vue, Angular, ou une API seule |
| La base de données | SQLite, PostgreSQL ou MySQL, et MongoDB pour un module choisi |
| L'apparence | Sept thèmes, dont Bootstrap, Material et Tailwind |

Ces mots sont nouveaux ? La leçon [Architectures, modules et contrats](/notions/architectures/) les explique un par un. En attendant, `fw new` propose un choix raisonnable.

## Ce que vous recevez dès le départ

| Besoin | Ce qui est déjà prêt |
|---|---|
| Gérer les données | Une [administration](/notions/administration/) avec recherche, droits et journal des actions |
| Reconnaître les personnes | Des [comptes](/notions/comptes/), des groupes et la double authentification |
| Créer des écrans | Une commande écrit la liste, les formulaires, l'API et leurs tests |
| Se protéger | Des [protections](/notions/securite/) actives sans rien régler |
| Parler à d'autres logiciels | Une [API](/notions/openapi/) documentée, à essayer dans Swagger |
| Prévenir et attendre | Des courriels, des notifications et des tâches de fond |
| Mettre en ligne | Un dossier [deploiement](/notions/deployer/) tenu à jour |

Le code produit est à vous. `fw` ne réécrit jamais un fichier que vous avez modifié : s'il doit y toucher, il s'arrête et le nomme.

## Essayer

Il faut seulement Rust, en version 1.100 ou plus récente.

```bash
cargo install imbolo --version {{version}} --locked
fw new ma-boutique
cd ma-boutique
fw migrate
fw serve
```

Votre application répond sur `http://127.0.0.1:3000`. La leçon [Créer son premier projet](/imbolo/premier-projet/) avance pas à pas à partir d'ici.

## Pour qui ?

| Vous êtes | Imbolo vous aide à |
|---|---|
| Débutant | Voir une vraie application complète, puis comprendre chaque pièce |
| Seul sur un projet | Partir avec les comptes, l'administration et les tests déjà faits |
| Une équipe | Donner à chacun un module, avec des règles vérifiées par `fw check` |

## Où en est le projet ?

La version `{{version}}` est la première. Ses commandes sont testées à chaque changement. Soyez prévenu de trois choses :

1. Aucune application n'a encore été mise en ligne avec Imbolo. Commencez par un petit projet.
2. Avant la version `1.0.0`, une nouvelle version peut demander d'adapter votre code. Le [journal des changements]({{imbolo}}/blob/main/CHANGELOG.md) le dit.
3. Il n'a pas encore été essayé sur Windows ni sur macOS.

Imbolo est gratuit et libre, sous licence MIT. Son code est [sur GitHub]({{imbolo}}), et ses paquets sont [sur crates.io](https://crates.io/crates/imbolo).

## Et maintenant ?

| Vous voulez | Commencez ici |
|---|---|
| Apprendre le langage | [Le parcours Rust](/rust/) |
| Construire une boutique, étape par étape | [Le parcours Imbolo](/imbolo/) |
| Comprendre une notion précise | [Imbolo de A à Z](/notions/) |
| Voir à quoi sert chaque dossier | [Les fichiers de chaque type de projet](/notions/arborescences/) |
