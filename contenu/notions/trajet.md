+++
titre = "Le trajet d'une demande"
resume = "Suivre un clic du navigateur jusqu'à la base de données, et apprendre les mots dont tout le reste dépend."
minutes = 20
+++

## À quoi sert cette rubrique

Le parcours [Imbolo](/imbolo/) construit une boutique, étape après étape. Ici, chaque leçon prend **une seule notion** et en fait le tour : à quoi elle sert, comment l'écrire, toutes ses possibilités, l'erreur que tout le monde fait.

Vous pouvez lire dans l'ordre, ou venir chercher un mot. Les exemples forment un petit projet, une bibliothèque de quartier. Si `fw` n'est pas encore installé, la leçon [Créer son premier projet](/imbolo/premier-projet/) montre comment faire.

```bash execute
fw new bibliotheque --interface serveur --no-input
cd bibliotheque
```

## Un clic, puis une réponse

> **Dans la vie.** Au guichet d'une bibliothèque, vous donnez un papier avec le titre voulu. Le guichet vérifie votre carte. La bibliothécaire sait où chercher. Le magasinier descend en réserve. Puis le livre remonte jusqu'à vous.

Une application web fait la même chose à chaque clic :

```schema
Le trajet d'une demande, de l'écran à la base
La demande : le navigateur demande une adresse
La route : reconnaît l'adresse et vérifie le droit d'entrer
La fonction : lit ce qui est envoyé et choisit quoi faire
Le service : enchaîne les étapes et applique les règles
Le stockage : lit ou écrit dans la base de données
La réponse : une page ou du JSON, avec un numéro
```

Chaque boîte a un seul travail. Quand quelque chose ne va pas, vous savez donc où regarder.

## Voir une demande de près

Lancez le projet :

```bash serveur
fw serve
```

`curl` est un navigateur sans écran : il montre la demande telle qu'elle est. L'option `-i` affiche aussi l'en-tête de la réponse.

```bash requete
curl -si http://127.0.0.1:3000/ | head -n 1
curl -si http://127.0.0.1:3000/nulle-part | head -n 1
```

```text attendu
HTTP/1.1 200 OK
HTTP/1.1 404 Not Found
```

La première adresse existe. La seconde non, et la réponse le dit par un numéro que tous les programmes comprennent. Dans un navigateur, la même adresse montre une page d'erreur lisible.

### Lire cette commande

| Morceau | Ce qu'il fait |
|---|---|
| `curl` | Envoie une demande et montre la réponse |
| `-s` | Se tait sur l'avancement du téléchargement |
| `-i` | Montre l'en-tête avant le contenu |
| `http://127.0.0.1` | Cette machine-ci. Personne d'autre ne peut ouvrir cette adresse |
| `:3000` | Le numéro de porte où l'application écoute |
| `/nulle-part` | Le chemin, la partie que la route compare à sa liste |
| `head -n 1` | Ne garde que la première ligne |

La réponse `HTTP/1.1 404 Not Found` se lit en trois morceaux : la langue parlée, le numéro, puis sa traduction en anglais. Seul le numéro compte pour un programme.

## La méthode : ce que l'on veut faire

L'adresse dit **où**. La méthode dit **quoi**.

| Méthode | Intention | Au guichet |
|---|---|---|
| `GET` | Lire, sans rien changer | « Montrez-moi ce livre » |
| `POST` | Ajouter, ou envoyer un formulaire | « Voici un nouveau livre » |
| `PUT` | Remplacer entièrement | « Cette fiche remplace l'ancienne » |
| `PATCH` | Changer une partie | « Corrigez seulement le titre » |
| `DELETE` | Supprimer | « Retirez-le du catalogue » |

Une règle à retenir pour toujours : un `GET` ne modifie rien. Un moteur de recherche visite tous vos liens. Si l'un d'eux supprimait un livre, votre catalogue serait vide demain.

## Le numéro : comment ça s'est passé

Le premier chiffre suffit pour comprendre.

| Numéro | Sens | Exemple |
|---|---|---|
| 200 à 299 | Réussi | 200 lu, 201 créé, 204 fait et rien à montrer |
| 300 à 399 | Allez voir ailleurs | 303 après un formulaire réussi |
| 400 à 499 | La demande a un problème | 401 connexion requise, 403 droit insuffisant, 404 absent, 422 contenu incorrect |
| 500 à 599 | Le serveur a un problème | 500 panne, 503 momentanément indisponible |

## Les mots du voyage

| Mot | Sens |
|---|---|
| Serveur | Le programme qui attend les demandes et y répond |
| Client | Celui qui demande : navigateur, téléphone, autre programme |
| Port | Le numéro de la porte du serveur, ici `3000` |
| En-tête | Une information à côté du contenu, comme la langue voulue |
| Corps | Le contenu envoyé, par exemple un formulaire rempli |
| JSON | Une façon d'écrire des données que tous les programmes lisent |
| Cookie | Un petit ticket gardé par le navigateur et rendu à chaque demande |
| Session | La mémoire de « cette personne est connectée » |

## L'erreur classique : chercher au mauvais endroit

La page affiche une erreur, et l'on relit dix fois le HTML. Regardez d'abord le numéro :

1. 404 : la route n'existe pas, ou l'adresse est mal écrite.
2. 401 ou 403 : la règle d'accès a fait son travail.
3. 422 : la règle du métier a refusé une valeur. La réponse dit laquelle.
4. 500 : le détail est dans le terminal de `fw serve`, jamais dans la page. Un visiteur ne doit pas lire vos secrets.

## Exercice : jouer au navigateur

Sans lancer de commande, dites la méthode et le numéro attendus.

1. Ouvrir la liste des livres.
2. Ajouter un livre depuis un programme, avec succès.
3. Ajouter un livre sans titre.
4. Supprimer un livre alors que l'on n'est pas connecté.

<details>
<summary>Voir la solution</summary>

| Situation | Méthode | Numéro |
|---|---|---|
| Ouvrir la liste | `GET` | 200 |
| Ajouter avec succès | `POST` | 201 |
| Ajouter sans titre | `POST` | 422 |
| Supprimer sans connexion | `DELETE` | 401 |

Dans le dernier cas, la route refuse avant tout le reste. Le service et la base ne sont même pas dérangés.

</details>

## À retenir

1. Une adresse dit où, une méthode dit quoi, un numéro dit comment ça s'est passé.
2. Un `GET` ne change jamais rien.
3. Route, fonction, service, stockage : chacun a un seul travail.
