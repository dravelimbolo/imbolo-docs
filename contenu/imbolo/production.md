+++
titre = "Mettre en production"
resume = "Installer l'application sur un serveur, avec HTTPS, et la mettre à jour sans mauvaise surprise."
minutes = 45
+++

## Le jour de l'ouverture

Votre ordinateur est l'atelier : on y essaie, on y casse. La **production** est le magasin ouvert au public.

> **Dans la vie.** Avant d'ouvrir un restaurant, on vérifie la porte, l'extincteur et la caisse. Le premier client ne doit pas découvrir un fil électrique qui dépasse.

Imbolo est plus strict en production : s'il manque un réglage de sécurité, l'application refuse de démarrer et dit lequel.

| | Sur votre ordinateur | En production |
|---|---|---|
| Adresse | `http://127.0.0.1:3000` | `https://votre-domaine` |
| Messages | Dans un dossier | Vraiment envoyés |
| Documentation de l'API | Visible | Absente |
| Réglage manquant | Une valeur d'essai | Démarrage refusé |

## Ce qu'il vous faut

1. Un serveur avec [Docker](https://docs.docker.com/engine/install/), et les ports 80 et 443 ouverts.
2. Un nom de domaine qui mène à ce serveur.
3. Un service d'envoi de messages, si vous avez ajouté `mail`.

**Docker** emballe l'application avec tout ce dont elle a besoin.

> **Dans la vie.** Un déménagement avec des cartons fermés : peu importe le camion et la maison, le contenu arrive pareil.

Le dossier `deploiement` est déjà prêt. `fw` l'a tenu à jour à chaque module ajouté :

| Fichier | Rôle |
|---|---|
| `Dockerfile` | La façon d'emballer |
| `compose.yaml` | Les programmes à lancer, et dans quel ordre |
| `.env.example` | Les réglages à remplir |

```schema
Ce que lance compose.yaml
Le serveur frontal : reçoit le public, en HTTPS
Les migrations : préparent les bases, avant tout le reste
L'application : répond aux demandes
Les services : les modules que vous avez sortis
```

## Remplir les réglages

```bash
cd deploiement
cp .env.example .env
```

Ouvrez `.env` et remplissez chaque valeur. Les secrets se fabriquent au hasard, avec `openssl rand -hex 32`. Ne les inventez pas : on invente toujours quelque chose de devinable.

Les réglages de l'application vont dans `.env.application` :

```text exemple deploiement/.env.application
FW_ADMIN_EMAIL=vous@votre-domaine.fr
FW_ADMIN_PASSWORD=une longue phrase connue de vous seul
FW_MAIL_URL=smtps://nom:secret@smtp.votre-domaine.fr
FW_MAIL_FROM=Boutique <bonjour@votre-domaine.fr>
```

Après votre première connexion, retirez les deux premières lignes.

Git et Docker ignorent ces deux fichiers. Vérifiez-le une fois, cela prend une seconde :

<!-- verifier
cd deploiement
cat > .env <<FIN
FW_DOMAIN=localhost
FW_INTERNAL_TOKEN=$(openssl rand -hex 32)
FW_HTTP_PORT=8080
FW_HTTPS_PORT=8443
FIN
cat > .env.application <<FIN
FW_MAIL_URL=smtps://nom:secret@smtp.example.org
FW_MAIL_FROM=Boutique <boutique@example.org>
FIN
cd ..
-->

```bash execute
git status --short deploiement
```

La commande n'affiche rien : vos secrets ne partiront pas avec le code.

<!-- verifier
test -z "$(git status --short deploiement)"
cd deploiement
docker compose config --quiet
cd ..
-->

## Ouvrir

Depuis le dossier `deploiement` :

```bash
docker compose up --build --detach --wait
```

<!-- verifier production
cd deploiement
grep -o '^FW_[A-Z_]*' .env
docker compose up --build --detach --wait || { docker compose logs --tail 60; exit 1; }
for i in $(seq 30); do curl -sfk https://localhost:8443/sante && break; sleep 2; done
curl -sfk https://localhost:8443/horaires -H 'Accept: text/html' -H 'Accept-Language: fr' | grep -F '<h1>Horaires</h1>'
test "$(curl -sk -o /dev/null -w '%{http_code}' https://localhost:8443/documentation)" = 404
docker compose ps
docker compose down --volumes
cd ..
-->

La première fois, l'emballage dure plusieurs minutes. `--wait` rend la main quand tout répond. Le certificat HTTPS est demandé et renouvelé tout seul.

Si quelque chose manque, lisez le journal :

```bash
docker compose logs application
```

## Mettre à jour

C'est la même commande. Les migrations passent d'abord. Si l'une échoue, la nouvelle version ne démarre pas.

Avant chaque mise à jour, suivez toujours le même ordre :

1. Lancer `fw check`, avec l'audit cette fois.
2. Sauvegarder les bases.
3. Lancer la mise à jour.
4. Ouvrir le site et faire un vrai achat d'essai.

> **Dans la vie.** Une pilote d'avion expérimentée lit sa liste à chaque vol. Ce n'est pas parce qu'elle a oublié, c'est pour ne pas oublier.

## Sauvegarder

Rien ne sauvegarde vos bases à votre place : c'est à vous de l'organiser. Avec SQLite, les bases sont des fichiers du volume `donnees`. Avec PostgreSQL ou MySQL, il existe `pg_dump` et `mysqldump`.

Une sauvegarde que l'on n'a jamais essayé de relire n'est pas une sauvegarde. Restaurez-en une sur votre ordinateur de temps en temps, et gardez une copie ailleurs que sur le serveur.

## L'erreur classique : modifier un fichier créé par fw

`compose.yaml` et `Dockerfile` appartiennent à `fw`. Si vous les changez, il refusera de les mettre à jour. Écrivez vos ajouts dans `deploiement/compose.override.yaml`, que Docker lit en plus.

## Ce que cette leçon ne couvre pas

Le déploiement fourni vise un seul serveur, ce qui suffit longtemps. Répartir l'application sur plusieurs machines demande d'autres outils, et ce n'est pas fourni.

## Exercice : votre liste avant l'ouverture

Écrivez cinq questions auxquelles vous voulez répondre « oui » avant d'ouvrir au public.

<details>
<summary>Voir une réponse possible</summary>

1. Les secrets sont-ils tirés au hasard, et absents de Git ?
2. Le mot de passe d'administration a-t-il été retiré des réglages après la première connexion ?
3. Une sauvegarde a-t-elle été restaurée au moins une fois ?
4. Une personne sans rôle a-t-elle essayé d'ouvrir les pages réservées ?
5. Un message est-il vraiment arrivé dans une vraie boîte ?

</details>

## Vous êtes arrivé au bout

Vous avez une boutique avec des pages, des comptes, un catalogue, des fichiers, des messages, deux langues, des tâches de nuit et un service séparé. Et vous savez dire, pour chaque morceau, à quoi il sert et quand s'en passer.

La suite est à vous : un vrai projet, petit, terminé, et utilisé par une vraie personne. C'est là que l'on apprend le plus. La [documentation d'Imbolo]({{imbolo}}/blob/main/docs/README.md) détaille chaque réglage.

## À retenir

1. En production, un réglage de sécurité absent empêche le démarrage.
2. Les secrets sont tirés au hasard et restent hors de Git.
3. La mise à jour est la même commande que l'installation.
4. Les sauvegardes sont votre responsabilité, et se vérifient.
