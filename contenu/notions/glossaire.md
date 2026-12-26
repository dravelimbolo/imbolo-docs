+++
titre = "Glossaire de A à Z"
resume = "Chaque mot d'Imbolo en une phrase, avec la leçon qui l'explique."
minutes = 15
+++

## Comment s'en servir

> **Dans la vie.** Un dictionnaire ne se lit pas d'un trait. On l'ouvre quand un mot résiste.

Cherchez avec Ctrl et F. Chaque mot mène à la leçon qui le montre en action.

```schema
Trois familles de mots
Les mots du web : route, session, cookie. Ils servent partout
Les mots de l'architecture : module, contrat, événement
Les mots d'Imbolo : Access, Routes, frame, fw.toml
```

## A

| Mot | En une phrase | Leçon |
|---|---|---|
| `Access` | La règle d'entrée d'une adresse : `Public`, `Authenticated`, `Role` ou `Permission` | [Routes](/notions/routes/) |
| Adaptateur | Le code qui touche au monde extérieur : web, base, messages | [Dossiers](/notions/dossiers/) |
| API | Le guichet réservé aux programmes, en JSON | [API](/notions/api/) |
| Argon2 | La façon de ranger un mot de passe sans pouvoir le relire | [Comptes](/notions/comptes/) |
| Askama | L'outil qui remplit les gabarits | [Gabarits](/notions/gabarits/) |
| `Attempt` | Le numéro d'un essai de tâche | [Tâches](/notions/taches/) |
| Attribut | Une précision après le type d'un champ : `unique`, `min`, `default` | [Entité](/notions/types/) |
| Audit | La recherche de failles connues dans les bibliothèques | [Sécurité](/notions/securite/) |
| Authentification | Prouver qui l'on est | [Comptes](/notions/comptes/) |
| Autorisation | Vérifier ce que l'on a le droit de faire | [Comptes](/notions/comptes/) |

## B et C

| Mot | En une phrase | Leçon |
|---|---|---|
| `build` | La fonction où un module demande ce qu'il lui faut | [Notifications](/notions/notifications/) |
| Câblage | Le branchement des modules, écrit par `fw` dans `generated` | [Dossiers](/notions/dossiers/) |
| `Cache` | Une réponse gardée un moment pour aller plus vite | [Cache](/notions/cache/) |
| Cas d'usage | Une action complète, comme « prêter un livre » | [Dossiers](/notions/dossiers/) |
| Champ | Une case d'une fiche, avec un type | [Champs](/notions/champs/) |
| Client séparé | Un écran en React, Vue ou Angular | [Clients](/notions/clients/) |
| Composant | Une pièce d'écran prête à poser, comme `ui::champ` | [Composants](/notions/composants/) |
| Contrat | La liste des questions auxquelles un module répond | [Architectures](/notions/architectures/) |
| Contrôleur | La fonction qui lit la demande et rend la réponse | [Contrôleur](/notions/controleur/) |
| CORS | La permission donnée au script d'un autre site de lire vos réponses. Imbolo ne l'ouvre pas | [CSRF](/notions/csrf/) |
| Cookie | Un petit texte que le navigateur garde et renvoie | [Comptes](/notions/comptes/) |
| Critère | Ce qui réduit une liste : un mot, une langue, une valeur | [Recherche](/notions/recherche/) |
| CRUD | Créer, lire, modifier, supprimer | [Champs](/notions/champs/) |
| CSRF | Un autre site qui agit avec votre session | [CSRF](/notions/csrf/) |

## D et E

| Mot | En une phrase | Leçon |
|---|---|---|
| `Date` | Un jour, sans heure ni fuseau | [Langues](/notions/langues/) |
| Débit | Combien de demandes par seconde | [Sécurité](/notions/securite/) |
| `Decimal` | Un nombre à virgule exact, pour l'argent | [Entité](/notions/types/) |
| `depend_de` | Les modules dont on appelle le contrat | [Notifications](/notions/notifications/) |
| Déploiement | La mise en ligne | [Déployer](/notions/deployer/) |
| Domaine | Les règles du métier, sans technique | [Dossiers](/notions/dossiers/) |
| `done` | La redirection après un formulaire réussi | [Formulaires](/notions/formulaires/) |
| Double authentification | Un mot de passe et un code du téléphone | [Connexion sûre](/notions/connexion-sure/) |
| `ecoute` | Les modules dont on reçoit les événements | [Événements](/notions/evenements/) |
| En-tête | Une consigne ou une précision jointe à une demande ou à une réponse | [Sécurité](/notions/securite/) |
| Entité | Une chose que l'application garde et reconnaît à son numéro, comme un membre | [Modèle](/notions/modele/) |
| `Error`, `ErrorKind` | Un refus expliqué, et sa sorte | [Erreurs](/notions/erreurs/) |
| `Event` | Un fait annoncé aux autres modules | [Événements](/notions/evenements/) |

## F et G

| Mot | En une phrase | Leçon |
|---|---|---|
| `FileStore` | L'endroit où sont rangés les fichiers | [Fichiers](/notions/fichiers/) |
| Filtre | Transforme une valeur en l'affichant, comme `upper` | [Filtres](/notions/filtres/) |
| `Form` | Lit un formulaire envoyé et vérifie ses types | [Formulaires](/notions/formulaires/) |
| `FormState` | Ce que la personne a écrit, avec un message par erreur | [Formulaires](/notions/formulaires/) |
| `frame` | Ce que toute page connaît : menu, personne, langue | [Gabarits](/notions/gabarits/) |
| Fuseau | La façon locale de dire l'heure | [Langues](/notions/langues/) |
| `fw` | La commande d'Imbolo | [Commandes](/notions/commandes/) |
| `fw.toml` | La carte d'identité du projet | [Réglages](/notions/reglages/) |
| Gabarit | Une page à trous | [Gabarits](/notions/gabarits/) |

## H à L

| Mot | En une phrase | Leçon |
|---|---|---|
| Hexagonal | Le métier au centre, la technique autour | [Architectures](/notions/architectures/) |
| `Hub` | Le groupe des lignes ouvertes | [Notifications](/notions/notifications/) |
| `Identity` | La personne connectée : son numéro et ses rôles | [Comptes](/notions/comptes/) |
| Idempotent | Que l'on peut refaire sans dommage | [Tâches](/notions/taches/) |
| Index | La table des matières d'une table | [Migrations](/notions/migrations/) |
| Injection | Un texte pris pour du code | [Sécurité](/notions/securite/) |
| Injection de dépendances | Donner à une pièce ce dont elle a besoin, au lieu de la laisser le chercher | [Service](/notions/service/) |
| `Input` | Un corps JSON lu et vérifié | [Routes](/notions/routes/) |
| `Instant` | Un moment précis, en UTC | [Langues](/notions/langues/) |
| `Job` | La description d'un travail à faire plus tard | [Tâches](/notions/taches/) |
| Journal | Ce qui s'est passé, ligne par ligne | [Santé](/notions/observer/) |

## M et N

| Mot | En une phrase | Leçon |
|---|---|---|
| `Mailer` | L'outil qui envoie des messages | [Messages](/notions/messages/) |
| Manifeste | L'autre nom de `fw.toml` | [Réglages](/notions/reglages/) |
| Mesures | Des nombres qui montrent la vitesse et les pannes | [Santé](/notions/observer/) |
| Microservices | Des modules qui ont chacun leur programme | [Évoluer](/notions/evoluer/) |
| Middleware | Une étape commune à toutes les demandes | [Couches](/notions/couches/) |
| Migration | Un changement de table, numéroté et rejouable | [Migrations](/notions/migrations/) |
| Module | Un sujet, avec ses règles et ses tables | [Architectures](/notions/architectures/) |
| Monolithe | Un seul programme | [Architectures](/notions/architectures/) |
| N-tiers | Un rangement en étages | [Architectures](/notions/architectures/) |
| Notification | Un avis dans la page ouverte | [Notifications](/notions/notifications/) |

## O et P

| Mot | En une phrase | Leçon |
|---|---|---|
| OpenAPI | La notice de l'API, lisible par une machine | [OpenAPI](/notions/openapi/) |
| ORM | Le traducteur entre Rust et la base | [L'ORM](/notions/orm/) |
| Outbox | La boîte où attend une annonce | [Événements](/notions/evenements/) |
| `Path` | Un morceau de l'adresse, lu et vérifié | [Routes](/notions/routes/) |
| Prometheus | L'outil qui relève les mesures | [Santé](/notions/observer/) |

## R

| Mot | En une phrase | Leçon |
|---|---|---|
| Relation | Un lien entre deux fiches | [Relations](/notions/relations/) |
| Repository | Le trait qui dit comment lire et ranger | [Repository](/notions/repository/) |
| Requête | Une demande, à l'application ou à la base | [Trajet](/notions/trajet/) |
| Ressource | Une chose que l'on gère, créée en une commande | [Champs](/notions/champs/) |
| Rôle | Un droit donné à une personne, comme `admin` | [Comptes](/notions/comptes/) |
| Rollback | Le retour en arrière | [Évoluer](/notions/evoluer/) |
| Route | Une adresse, une règle, une fonction | [Routes](/notions/routes/) |

## S

| Mot | En une phrase | Leçon |
|---|---|---|
| Saga | Une suite d'étapes que l'on sait défaire | [Évoluer](/notions/evoluer/) |
| SBOM | La liste des bibliothèques employées | [Santé](/notions/observer/) |
| `Schedule` | Le rendez-vous d'une tâche | [Tâches](/notions/taches/) |
| SeaORM | L'ORM employé par Imbolo | [L'ORM](/notions/orm/) |
| Service | Un cas d'usage, ou un module séparé, selon la phrase | [Service](/notions/service/) |
| Session | Le ticket d'une personne connectée | [Comptes](/notions/comptes/) |
| Sonde | L'adresse qui dit « je suis vivante » | [Santé](/notions/observer/) |
| Swagger | La page qui montre et essaie l'API | [OpenAPI](/notions/openapi/) |

## T à Z

| Mot | En une phrase | Leçon |
|---|---|---|
| Tableau de bord | Une page qui montre l'essentiel d'un coup d'œil | [Tableau de bord](/notions/tableau-de-bord/) |
| Tâche | Un travail fait après la réponse | [Tâches](/notions/taches/) |
| Test | Une preuve que la machine relit | [Tests](/notions/tests/) |
| Thème | L'apparence de tous les écrans | [Composants](/notions/composants/) |
| Trait | Une promesse en Rust : « je sais faire ceci » | [Traits](/rust/traits-et-generiques/) |
| Transaction | Tout, ou rien | [Tâches](/notions/taches/) |
| `Upgrade`, `Socket` | Ouvrir une ligne, puis parler dedans | [Notifications](/notions/notifications/) |
| UTC | L'heure de référence de la planète | [Langues](/notions/langues/) |
| `v1` | La version de l'API, dans son adresse | [API](/notions/api/) |
| Variable | Un réglage de la machine | [Réglages](/notions/reglages/) |
| WebSocket | Une ligne qui reste ouverte | [Notifications](/notions/notifications/) |
| `Worker` | Celui qui fait la tâche | [Tâches](/notions/taches/) |
| XSS | Un texte qui devient un script dans la page | [Sécurité](/notions/securite/) |

## Je veux…

| Je veux… | J'ouvre |
|---|---|
| Afficher une page | [Routes](/notions/routes/), puis [Gabarits](/notions/gabarits/) |
| Recevoir un formulaire | [Formulaires](/notions/formulaires/) |
| Enregistrer une nouvelle chose | [Champs](/notions/champs/) |
| Ranger une adresse, un prix, un long texte | [Types](/notions/types/) |
| Relier deux choses | [Relations](/notions/relations/) |
| Ajouter une colonne | [Migrations](/notions/migrations/) |
| Écrire une action qui n'existe pas encore | [Couches](/notions/couches/) |
| Refuser une valeur | [Erreurs](/notions/erreurs/) |
| Réserver une page à certains | [Comptes](/notions/comptes/) |
| Relier un écran React, Vue ou Angular | [Relier](/notions/relier/) |
| Envoyer un message | [Messages](/notions/messages/) |
| Faire un travail chaque nuit | [Tâches](/notions/taches/) |
| Faire parler deux modules | [Notifications](/notions/notifications/) pour demander, [Événements](/notions/evenements/) pour annoncer |
| Aller plus vite | [Santé](/notions/observer/) pour mesurer, puis [Cache](/notions/cache/) |
| Mettre en ligne | [Déployer](/notions/deployer/) |

## L'erreur classique : apprendre les mots par cœur

Un mot que l'on n'a pas employé s'oublie en deux jours. Choisissez-en un, ouvrez sa leçon, et tapez l'exemple. Vos doigts s'en souviendront.

## Exercice : expliquer sans jargon

Expliquez à quelqu'un qui ne programme pas : une session, une migration et un événement.

<details>
<summary>Voir une réponse possible</summary>

1. Une session est le ticket de vestiaire : on ne redemande pas votre nom à chaque fois.
2. Une migration, ce sont des travaux dans une maison habitée, notés dans un carnet.
3. Un événement est une annonce au haut-parleur : celui qui parle ne sait pas qui écoute.

Si la personne a compris, vous aussi.

</details>

## À retenir

1. Un mot nouveau se cherche ici, puis s'apprend dans sa leçon.
2. Les mots du web servent dans tous les frameworks.
3. Expliquer simplement est le meilleur test.
4. Le parcours est fini : construisez quelque chose de petit, et montrez-le.
