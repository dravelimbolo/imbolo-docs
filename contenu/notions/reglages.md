+++
titre = "Tous les réglages"
resume = "Savoir où se décide chaque chose, et retrouver chaque clé de fw.toml et chaque variable."
minutes = 25
+++

## Les plans et les boutons

> **Dans la vie.** Le plan d'une maison dit où sont les murs. Le thermostat dit combien il fait. On ne refait pas le plan parce qu'il fait froid.

`fw.toml` s'appelle aussi le **manifeste** du projet.

| | Le plan : `fw.toml` | Les boutons : les variables `FW_…` |
|---|---|---|
| Décide | De la forme du projet | De la façon de tourner ici |
| Change | Avec le code | D'une machine à l'autre |
| Dans Git | Oui | Non |
| Peut contenir un secret | Jamais | Oui |

Une question suffit : « est-ce différent chez moi et en ligne ? » Si oui, c'est une variable.

## Tourner un bouton

Une variable se place devant la commande :

```bash serveur
FW_BODY_LIMIT=100 fw serve
```

Cent octets, c'est très peu. Une demande plus longue est refusée :

```bash requete
curl -s -o /dev/null -w '%{http_code}\n' -b ../moi.txt \
  http://127.0.0.1:3000/api/v1/catalogue/etiquettes -H 'Content-Type: application/json' \
  -d "{\"nom\":\"$(printf 'a%.0s' $(seq 200))\"}"
```

```text attendu
413
```

### Lire cet essai

| Morceau | Ce qu'il fait |
|---|---|
| `FW_BODY_LIMIT=100` | Donne une valeur à la variable, pour **cette** commande seulement |
| `fw serve` | Démarre l'application, qui lit la variable une fois, au départ |
| `printf 'a%.0s' $(seq 200)` | Fabrique un nom de 200 lettres |
| `-o /dev/null` | Jette le contenu de la réponse |
| `-w '%{http_code}\n'` | Affiche seulement son numéro |
| `413` | « Trop gros » |

Changer une variable pendant que l'application tourne ne fait rien. Arrêtez-la, puis relancez-la.

Pour garder un réglage tout le temps, trois endroits existent :

| Où | Exemple |
|---|---|
| Devant la commande | Un essai, comme ici |
| Dans le terminal, avec `export FW_LOG=debug` | Une séance de travail |
| Dans `deploiement/.env.application` | L'application en ligne |

## En ligne, rien n'est deviné

`fw serve` active le mode de développement, qui est indulgent. Lancée sans lui, l'application exige ce qui manque :

```bash execute
(cargo run --quiet --bin bibliotheque || true) 2>&1 | tail -2
```

```text attendu
FW_
```

Elle refuse de démarrer et nomme la variable. Mieux vaut une porte fermée qu'une porte mal fermée.

## L'application

| Variable | Au départ | Rôle |
|---|---|---|
| `FW_ADDRESS` | `127.0.0.1:3000` | Où écouter |
| `FW_PUBLIC_URL` | | L'adresse vue par les visiteurs, pour les liens des messages |
| `FW_DATA_DIR` | Dossier courant | Bases SQLite et messages d'essai |
| `FW_LOG` | `info` | `error`, `warn`, `info`, `debug` ou `trace` |
| `FW_DOCUMENTATION` | | `1` montre `/docs` même en ligne |
| `FW_CLIENT_DIR` | `client/dist` | Client séparé déjà construit |
| `FW_DEVELOPMENT` | | `1` retire les exigences de HTTPS. Jamais en ligne |

En développement, le client séparé lit aussi `FW_API_URL` : l'adresse de l'API, `http://127.0.0.1:3000` au départ.

## Les bases

| Variable | Rôle |
|---|---|
| `FW_<MODULE>_DATABASE_URL` | L'adresse de la base d'un module, comme `FW_CATALOGUE_DATABASE_URL` |
| `FW_AUTO_MIGRATE` | `1` prépare les tables au démarrage. Pour les essais |

## Les comptes

| Variable | Rôle |
|---|---|
| `FW_ADMIN_EMAIL`, `FW_ADMIN_PASSWORD` | Première personne `admin`, quand `fw superuser` n'est pas possible. À retirer ensuite |
| `FW_LOGIN_LIMIT` | Échecs par minute depuis une adresse, 20 au départ |
| `FW_AUTH_PROVIDERS` | Fournisseurs acceptés, comme `google,github` |
| `FW_AUTH_<NOM>_CLIENT_ID`, `FW_AUTH_<NOM>_CLIENT_SECRET` | Ce que donne le fournisseur |
| `FW_AUTH_<NOM>_ISSUER` | Son adresse, pour un fournisseur que `fw` ne connaît pas |

## Les messages

| Variable | Rôle |
|---|---|
| `FW_MAIL_URL` | Le serveur d'envoi |
| `FW_MAIL_FROM` | L'expéditeur |

## Les limites

| Variable | Au départ | Limite |
|---|---|---|
| `FW_BODY_LIMIT` | 1 Mio | Taille d'une demande, en octets |
| `FW_FILE_LIMIT` | 5 Mio | Taille d'un fichier, en octets |
| `FW_TIMEOUT` | 30 | Durée d'une demande, en secondes |
| `FW_RATE_LIMIT` | 50 | Demandes par seconde et par personne |
| `FW_REQUEST_LIMIT` | 1 000 | Demandes traitées en même temps |
| `FW_REQUEST_LIMIT_PER_CLIENT` | 100 | Demandes traitées en même temps pour une personne |
| `FW_CONNECTION_LIMIT_PER_CLIENT` | 500 | Connexions ouvertes par une personne |
| `FW_HEADER_TIMEOUT` | 75 | Secondes laissées pour envoyer les en-têtes |
| `FW_SOCKET_LIMIT` | 1 000 | Lignes ouvertes en tout |
| `FW_SOCKET_LIMIT_PER_CLIENT` | 20 | Lignes ouvertes par personne |
| `FW_SOCKET_INTERVAL` | 30 | Secondes entre deux vérifications d'une ligne |

## Derrière un autre serveur

| Variable | Rôle |
|---|---|
| `FW_TRUSTED_PROXIES` | Adresses des serveurs frontaux que l'on croit |
| `FW_TRUSTED_ORIGINS` | Autres sites autorisés à écrire chez vous |

## Surveiller

| Variable | Rôle |
|---|---|
| `FW_METRICS_ADDRESS` | Où donner les mesures. Rien n'est mesuré sans elle |
| `FW_HEALTH_ADDRESS` | Sonde d'un service séparé, `127.0.0.1:3001` au départ |

## Avec des services séparés

| Variable | Rôle |
|---|---|
| `FW_<MODULE>_URL` | Où l'application trouve le service |
| `FW_<MODULE>_INTERNAL_URL` | Où un autre module trouve son contrat |
| `FW_INTERNAL_ADDRESS` | Adresse réservée aux services, `127.0.0.1:3100` au départ |
| `FW_INTERNAL_TOKEN` | Secret qu'ils partagent |
| `FW_TLS_DIRECTORY` | Dossier des certificats |

`fw serve` et le déploiement fourni remplissent ces cinq-là pour vous.

## Le déploiement fourni

Ces variables vont dans `deploiement/.env` :

| Variable | Rôle |
|---|---|
| `FW_DOMAIN` | Votre nom de domaine |
| `FW_DATABASE_PASSWORD` | Mot de passe de la base fournie |
| `FW_IMAGE` | Nom de l'image Docker |
| `FW_HTTP_PORT`, `FW_HTTPS_PORT` | Ports publics, 80 et 443 au départ |
| `FW_PROXY_SUBNET`, `FW_PROXY_ADDRESS` | Réseau du serveur frontal, si le sien est déjà pris |

Les autres vont dans `deploiement/.env.application`.

Vous verrez parfois `FW_DESCRIPTION_ONLY`. `fw` s'en sert pour lire l'API sans ouvrir de base. Vous n'avez pas à y toucher.

## Et `fw.toml` ?

| Clé | Rôle | Leçon |
|---|---|---|
| `schema` | Version de ce fichier, toujours 1 | |
| `langues` | Les langues, la première par défaut | [Langues](/notions/langues/) |
| `architecture.code` | `n-tiers` ou `hexagonal` | [Architectures](/notions/architectures/) |
| `architecture.deploiement` | `monolithe`, `monolithe-modulaire`, `evenementiel`, `microservices` | [Architectures](/notions/architectures/) |
| `defaults.database` | Base des nouveaux modules | [L'ORM](/notions/orm/) |
| `interface.clients` | `serveur`, `react`, `vue`, `angular` | [Clients](/notions/clients/) |
| `interface.theme` | L'apparence | [Composants](/notions/composants/) |
| `interface.gabarits` | `askama` ou `vue` | [Gabarits](/notions/gabarits/) |
| `interface.fuseau` | Le fuseau des pages | [Langues](/notions/langues/) |
| `modules.<nom>.database` | La base du module | [L'ORM](/notions/orm/) |
| `modules.<nom>.resources` | Ses ressources | Tenu par `fw` |
| `modules.<nom>.depend_de` | Les contrats qu'il appelle | [Notifications](/notions/notifications/) |
| `modules.<nom>.ecoute` | Les modules dont il reçoit les événements | [Événements](/notions/evenements/) |
| `modules.<nom>.execution` | `local` ou `service` | [Évoluer](/notions/evoluer/) |
| `modules.<nom>.transactions` | Les transactions réparties acceptées | [Évoluer](/notions/evoluer/) |

### Un `fw.toml` lu à voix haute

```toml
schema = 1
langues = ["fr", "en"]

[architecture]
code = "hexagonal"
deploiement = "evenementiel"

[modules.catalogue]
database = "sqlite"

[modules.prets]
database = "sqlite"
depend_de = ["catalogue"]
ecoute = ["catalogue"]
```

| Ligne | Se lit |
|---|---|
| `langues = ["fr", "en"]` | Le site parle français, et aussi anglais. Le premier sert quand on ne sait pas |
| `[architecture]` | Les lignes suivantes parlent de l'architecture |
| `deploiement = "evenementiel"` | Les modules ont le droit de s'écouter. Avec `monolithe-modulaire`, `ecoute` serait refusé |
| `[modules.prets]` | Les lignes suivantes parlent du module `prets` |
| `depend_de` | `prets` a le droit d'appeler le contrat de `catalogue`, et d'aucun autre |
| `ecoute` | `prets` est prévenu quand `catalogue` annonce quelque chose |

Un nom entre crochets ouvre une rubrique. Des guillemets entourent un texte. Des crochets après un `=` contiennent une liste.

`[limits]` fixe trois plafonds que `fw check` surveille :

| Clé | Au départ | Sens |
|---|---|---|
| `lignes_par_fichier` | 400 | Au-delà, le fichier fait trop de choses |
| `lignes_par_fonction` | 60 | Une fonction se lit sans faire défiler |
| `complexite` | 12 | Nombre de chemins possibles : un, plus un par `if` |

Après un changement dans `fw.toml`, lancez toujours `fw generate wiring`. Une faute de frappe est refusée avec son nom.

## L'erreur classique : le réglage qui dort

Vous écrivez `FW_TIME_OUT=60`. Rien ne se passe, et aucun message ne vient : cette variable n'existe pas, le vrai nom est `FW_TIMEOUT`. Une variable inconnue est ignorée, alors qu'une clé inconnue de `fw.toml` est refusée. Copiez les noms depuis cette page.

## Exercice : plan ou bouton ?

1. Le mot de passe de la base.
2. Le module `prets` appelle le contrat de `catalogue`.
3. Le site doit accepter des fichiers de 20 Mio.
4. Le site est aussi en anglais.

<details>
<summary>Voir la solution</summary>

1. Une variable, et un secret : `FW_PRETS_DATABASE_URL`.
2. `fw.toml`, avec `depend_de`. C'est vrai sur toutes les machines.
3. Une variable, `FW_FILE_LIMIT=20971520`. Pensez aussi à la limite du serveur frontal.
4. `fw.toml`, avec `langues`. Les traductions font partie du code.

</details>

## À retenir

1. `fw.toml` décrit le projet, les variables décrivent la machine.
2. Un secret n'est jamais dans `fw.toml`.
3. En ligne, un réglage de sécurité absent arrête le démarrage.
4. Une variable mal écrite ne prévient pas.
