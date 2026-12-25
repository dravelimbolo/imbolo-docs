+++
titre = "Déployer"
resume = "Ouvrir au public, mettre à jour et sauvegarder, sans mauvaise surprise."
minutes = 30
+++

## Ouvrir la porte

> **Dans la vie.** Répéter une pièce et la jouer sont deux métiers. Le soir de la première, on vérifie la salle, les sorties de secours et la billetterie.

| | Chez vous | En ligne |
|---|---|---|
| Lancement | `fw serve` | Docker |
| Adresse | `http://127.0.0.1:3000` | `https://votre-domaine` |
| Messages | Dans un dossier | Envoyés |
| `/docs` | Visible | Absente |
| Réglage manquant | Toléré | Démarrage refusé |

```schema
Ce que lance le dossier deploiement
Le serveur frontal : reçoit le public en HTTPS, seul visible de dehors
Les migrations : préparent les bases, puis s'arrêtent
L'application : démarre si les migrations ont réussi
Les bases et les services : dans un réseau fermé
```

Ce dossier est écrit par `fw`, et suit chaque module que vous ajoutez.

## La première fois

Il vous faut un serveur avec [Docker](https://docs.docker.com/engine/install/), les ports 80 et 443 ouverts, et un nom de domaine qui y mène.

**1. Les réglages.** Copiez le modèle et remplissez-le :

```bash
cp deploiement/.env.example deploiement/.env
openssl rand -hex 32
```

La deuxième commande fabrique un secret pour `FW_INTERNAL_TOKEN`. N'en inventez pas un : la tête humaine tire mal au hasard.

**2. Ceux de l'application**, dans `deploiement/.env.application` :

```text exemple deploiement/.env.application
FW_ADMIN_EMAIL=vous@votre-domaine.fr
FW_ADMIN_PASSWORD=une longue phrase connue de vous seul
FW_MAIL_URL=smtps://nom:secret@smtp.votre-domaine.fr
FW_MAIL_FROM=Bibliothèque <bonjour@votre-domaine.fr>
```

<!-- verifier
cat > deploiement/.env <<FIN
FW_DOMAIN=localhost
FW_INTERNAL_TOKEN=$(openssl rand -hex 32)
FIN
cat > deploiement/.env.application <<FIN
FW_MAIL_URL=smtps://nom:secret@smtp.example.org
FW_MAIL_FROM=Bibliotheque <bonjour@example.org>
FIN
docker compose --project-directory deploiement config --quiet
-->

**3. Vérifiez que les secrets restent chez vous :**

```bash execute
git check-ignore deploiement/.env deploiement/.env.application
```

```text attendu
deploiement/.env
deploiement/.env.application
```

Git affiche les deux noms : il les ignore bien.

**4. Lancez :**

```bash
cd deploiement
docker compose up --build --detach --wait
```

La première construction dure plusieurs minutes. Le certificat HTTPS est obtenu et renouvelé seul.

**5.** Connectez-vous, activez la [double authentification](/notions/connexion-sure/), puis retirez `FW_ADMIN_EMAIL` et `FW_ADMIN_PASSWORD`.

La leçon [Mettre en ligne](/imbolo/production/) lance ce déploiement pour de vrai, de bout en bout.

## Les commandes du quotidien

Depuis le dossier `deploiement` :

| Commande | Effet |
|---|---|
| `docker compose up --build --detach --wait` | Installe ou met à jour |
| `docker compose ps` | Qui tourne ? |
| `docker compose logs application` | Le journal |
| `docker compose restart` | Relance. Une fois par trimestre avec des services, pour leurs certificats |
| `docker compose down` | Arrête, sans toucher aux données |

`docker compose down --volumes` efface aussi les **données**. Ne l'écrivez jamais sur le serveur.

## Mettre à jour

1. `fw check`, avec l'audit.
2. Une sauvegarde.
3. La même commande que pour installer.
4. Une visite du site, comme le ferait une vraie personne.

Si une migration échoue, la nouvelle version ne démarre pas. Les visiteurs voient une panne, mais aucune donnée n'est abîmée. Remettez l'ancien code, relancez, puis cherchez calmement.

## Sauvegarder

Personne ne le fait à votre place.

| Base | Outil |
|---|---|
| SQLite | Copier le fichier, application arrêtée, ou `sqlite3 … ".backup …"` |
| PostgreSQL | `pg_dump` |
| MySQL | `mysqldump` |

> **Dans la vie.** Un parachute que l'on n'a jamais déplié n'est pas un parachute, c'est un sac.

Gardez une copie ailleurs que sur le serveur. Une fois par mois, restaurez-la chez vous.

## Changer sans casser

`compose.yaml` et `Dockerfile` appartiennent à `fw`. Vos ajouts vont dans `deploiement/compose.override.yaml`, que Docker lit en plus :

```yaml
services:
  application:
    mem_limit: 512m
```

## Sans Docker

C'est possible. `cargo build --release` fabrique deux programmes : `migrate`, à lancer d'abord avec `up`, puis votre application. Placez devant un serveur qui parle HTTPS, comme Caddy ou nginx. Donnez son adresse dans `FW_TRUSTED_PROXIES`, et gardez l'en-tête `Host`.

## Ce qui n'est pas fourni

Le déploiement vise **une** machine. Répartir l'application sur plusieurs, ou basculer sans une seconde d'arrêt, demande d'autres outils. Une bonne machine sert déjà beaucoup de monde : commencez par là.

## L'erreur classique : tester en ligne

« Ça marche chez moi, je le mets directement. » Gardez une deuxième copie, avec son propre domaine et de fausses données. Elle coûte peu, et c'est elle qui aura la mauvaise surprise.

## Exercice : la nuit difficile

Il est 22 h. Vous mettez à jour, et le site ne répond plus. Que faites-vous, dans l'ordre ?

<details>
<summary>Voir la solution</summary>

1. `docker compose ps` et `docker compose logs`. Le message nomme souvent la cause, comme une variable absente.
2. Si ce n'est pas clair en cinq minutes, remettez la version d'avant. On répare d'abord les visiteurs, ensuite le code.
3. Si une migration a déjà changé la base, l'ancien code peut ne plus la comprendre. C'est là que la sauvegarde sert.
4. Le lendemain, écrivez ce qui s'est passé, et le contrôle qui l'aurait évité.

Et la prochaine fois, le mardi matin plutôt que le vendredi soir.

</details>

## À retenir

1. `fw` tient le dossier `deploiement` à jour.
2. Les secrets sont tirés au hasard et restent hors de Git.
3. Sauvegarder, mettre à jour, visiter.
4. Une sauvegarde compte seulement si on a su la relire.
