+++
titre = "Les messages"
resume = "Confirmer une adresse, retrouver un mot de passe et écrire à quelqu'un, sans jamais déranger une vraie personne pendant les essais."
minutes = 30
+++

## Écrire à quelqu'un qui n'est pas là

> **Dans la vie.** La bibliothèque vous écrit : « votre réservation est arrivée ». Elle ne reste pas devant votre porte à attendre. Elle poste la lettre et retourne à son travail.

```bash execute
fw add mail
```

Cette commande donne deux choses : un outil, le `Mailer`, et une façon plus sûre de créer un compte.

## En développement, rien ne part

Sans réglage, chaque message est écrit dans un fichier du dossier `messages`. Vous pouvez essayer avec n'importe quelle adresse.

| Où | Ce qui se passe |
|---|---|
| `fw serve`, sans `FW_MAIL_URL` | Un fichier dans `messages` |
| Les tests | Toujours un fichier |
| En ligne | Un vrai envoi, et un refus de démarrer si un réglage manque |

## Créer un compte sans choisir le mot de passe

Avant, l'administrateur inventait un premier mot de passe, puis le dictait à la personne. Deux personnes le connaissaient. Désormais, il donne seulement l'adresse :

```schema
Prouver que l'adresse est à soi
Demander : l'administrateur donne une adresse, sans mot de passe
Écrire : un lien part vers cette adresse
Choisir : la personne ouvre le lien et choisit son mot de passe
Entrer : elle seule connaît ce mot de passe
```

```bash serveur
fw serve
```

```bash requete
curl -s -w ' %{http_code}\n' -b ../moi.txt http://127.0.0.1:3000/api/v1/auth/comptes \
  -H 'Content-Type: application/json' -d '{"email":"paul@example.org"}'
sleep 1
grep -rh -A 12 'paul@example.org' messages | grep jeton
```

```text attendu
201
http://127.0.0.1:3000/auth/pages/mot-de-passe/choix
```

Le compte existe déjà, mais personne ne peut encore y entrer.

Si vous [ouvrez l'inscription](/notions/comptes/), le même lien part quand quelqu'un s'inscrit. La réponse est alors `202`, « c'est noté, je m'en occupe », que l'adresse ait déjà un compte ou non. Un curieux n'apprend donc rien.

Choisissons le mot de passe, avec le jeton du lien :

```bash requete
jeton=$(grep -rh 'jeton=' messages | tail -1 | sed 's/.*jeton=//')
curl -s -w '%{http_code}\n' http://127.0.0.1:3000/api/v1/auth/mot-de-passe/choix \
  -H 'Content-Type: application/json' -d "{\"token\":\"$jeton\",\"password\":\"paul-aime-les-fleuves\"}"
curl -s -c ../paul.txt http://127.0.0.1:3000/api/v1/auth/connexion \
  -H 'Content-Type: application/json' -d '{"email":"paul@example.org","password":"paul-aime-les-fleuves"}'
```

```text attendu
204
"roles":[]
```

Le mot de passe oublié suit le même chemin, à partir de `/auth/pages/mot-de-passe/oubli`.

| Règle | Pourquoi |
|---|---|
| Le lien vaut une heure | Une vieille boîte aux lettres ne sert plus à rien |
| Il ne sert qu'une fois | Le retrouver plus tard ne donne rien |
| L'ouvrir ne l'use pas | Un antivirus peut le visiter avant la personne |
| Trois messages par minute vers une adresse | On ne peut pas inonder quelqu'un |
| Changer de mot de passe ferme les sessions | Un voleur est mis dehors |

## Envoyer le vôtre

Un module reçoit le `Mailer` en le demandant dans `build` :

```rust
pub fn build(database: DatabaseConnection, mailer: Mailer) -> Module
```

Il faut aussi `imbolo-mail.workspace = true` dans son `Cargo.toml`, puis `fw generate wiring`. Ensuite :

```rust
mailer.send_later(Message {
    to: lecteur.courriel,
    subject: "Votre réservation est arrivée".to_owned(),
    text: format!("Suivez-la ici : {}", mailer.link("/reservations/12")),
});
```

### Lire ce code

| Morceau | Ce qu'il fait |
|---|---|
| `mailer` | L'outil d'envoi, reçu dans `build` |
| `send_later(…)` | Prend le message et rend la main tout de suite. Il n'y a donc pas de `.await` |
| `Message { … }` | La lettre : trois champs, tous obligatoires |
| `to` | L'adresse, relue dans la base et jamais devinée |
| `subject` | Le titre vu dans la boîte de réception. `.to_owned()` transforme un texte fixe en texte que le message possède |
| `text` | Le contenu. `format!` y place des valeurs, là où se trouvent les accolades |
| `mailer.link("/reservations/12")` | L'adresse complète, comme `https://exemple.fr/reservations/12` |

L'expéditeur n'apparaît pas : il vient de `FW_MAIL_FROM`, le même pour tous vos messages.

| Méthode | La personne attend ? | Si le serveur d'envoi est en panne |
|---|---|---|
| `send_later(message)` | Non | Deux nouveaux essais, puis une ligne dans le journal |
| `send(&message).await` | Oui | Vous recevez l'erreur |
| Une [tâche](/notions/taches/) qui appelle `send` | Non | Recommencée jusqu'à la réussite, même après un redémarrage |

`mailer.link` fabrique une adresse complète avec `FW_PUBLIC_URL`. N'employez jamais l'adresse trouvée dans la demande : un visiteur peut la falsifier, et le lien mènerait chez lui.

Les messages sont en texte simple. Ils se lisent partout, et rien ne peut s'y cacher.

## En ligne

| Variable | Exemple |
|---|---|
| `FW_MAIL_URL` | `smtps://nom:secret@smtp.exemple.fr` |
| `FW_MAIL_FROM` | `Bibliothèque <bonjour@exemple.fr>` |
| `FW_PUBLIC_URL` | `https://exemple.fr` |

La connexion au serveur d'envoi doit être chiffrée. Pour le port 587, écrivez `smtp://…:587?tls=required`.

Vos messages finissent dans les indésirables ? Le code n'y est pour rien. Demandez à votre hébergeur d'activer **SPF** et **DKIM** : deux signatures qui prouvent que vous avez le droit d'écrire au nom de votre domaine.

## L'erreur classique : répéter ce qu'un inconnu a écrit

Un formulaire « Nous écrire » envoie une confirmation qui recopie le texte reçu. Un malin y met une publicité et l'adresse d'une victime. Votre bibliothèque lui envoie alors la publicité, avec votre signature. Une confirmation a donc toujours un texte **fixe**.

## Exercice : lequel choisir ?

1. « Votre séance commence dans une heure », envoyé à 40 personnes.
2. « Nous avons bien reçu votre message. »
3. Un bouton « Envoyer un message d'essai », dans la page des réglages.

<details>
<summary>Voir la solution</summary>

1. Des tâches, une par personne. Si l'application redémarre au milieu, celles qui restent partent quand même.
2. `send_later`. Le perdre une fois par an n'est pas grave.
3. `send(…).await`. La personne veut justement savoir si l'envoi marche.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Envoyer des messages"
```

## À retenir

1. En développement, les messages restent dans un dossier.
2. Un compte naît quand son adresse est prouvée.
3. Un message important passe par une tâche.
4. Les liens viennent de `mailer.link`, jamais de la demande.
