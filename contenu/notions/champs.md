+++
titre = "Les champs d'une ressource"
resume = "Choisir le bon type, dire ce qui est facultatif, et créer d'un coup la table, l'API, les pages et les tests."
minutes = 30
+++

## Une fiche, des cases

> **Dans la vie.** Avant d'imprimer mille fiches de lecteur, on choisit les cases. Une case « date de naissance » trop petite se paie mille fois.

Une **ressource** est une chose que votre application gère : un livre, un auteur, une séance. Ses **champs** sont les cases de sa fiche.

```schema
Une ligne de commande, six résultats
La table : là où les fiches sont rangées
Les règles : ce qu'une fiche correcte contient
L'API : pour les programmes
Les pages : pour les personnes
La migration : pour préparer la base
Les tests : pour que cela reste vrai
```

## Les types

Le **type** dit ce que l'on a le droit d'écrire dans une case. Voici les plus courants :

| Type | Pour | Dans un formulaire | Dans la base |
|---|---|---|---|
| `text` | Un nom, un titre, une phrase | Champ de texte, 255 caractères au plus | Texte |
| `longtext` | Une description, un article | Plusieurs lignes | Texte long |
| `email`, `phone`, `url` | Une adresse, un téléphone, un site | Champ avec le bon clavier | Texte |
| `choice=a/b/c` | Une valeur parmi quelques-unes | Liste déroulante | Texte |
| `int` | Un nombre entier | Champ nombre | Entier sur 64 bits |
| `decimal` | Un prix, un poids | Champ nombre, avec virgule | Nombre exact |
| `bool` | Oui ou non | Case à cocher | Vrai ou faux |
| `date`, `time` | Un jour, une heure | Calendrier, heure | Date, heure |
| `datetime` | Un moment précis : rendez-vous | Calendrier et heure | Date et heure en UTC |
| `Auteur` | Un lien vers une autre ressource du module | Liste de choix | Identifiant de l'élément lié |
| `file?` | Une image, un document | Une page pour l'envoyer | Le fichier et sa description |

Chaque type apporte son contrôle. Avec `email`, vous n'écrivez pas la règle « il faut un @ » : elle est déjà là, dans l'API comme dans la page.

## Les attributs : préciser une case

Un **attribut** suit le type, après une virgule :

| Écriture | Se lit |
|---|---|
| `titre:text,min=2,max=80` | Un titre de 2 à 80 caractères |
| `isbn:text,unique` | Deux livres n'ont jamais le même |
| `note:int,min=1,max=5` | Une note de 1 à 5 |
| `prix:decimal,min=0,default=9.90` | Un prix jamais négatif, `9.90` déjà écrit dans le formulaire |

> **Dans la vie.** Sur un formulaire papier, la case dit « Téléphone » : c'est le nom. Sa taille montre ce qu'on y écrit : c'est le type. La petite note « 10 chiffres » en dessous est l'attribut.

Les livres de cette leçon restent simples, pour voir d'abord l'essentiel. La leçon suivante, [Décrire une entité complète](/notions/types/), construit une fiche de seize champs et explique chaque choix.

## Facultatif : le point d'interrogation

`?` après le type veut dire « cette case peut rester vide ».

| Écriture | En Rust | Dans le formulaire |
|---|---|---|
| `salle:text` | `String` | Obligatoire |
| `salle:text?` | `Option<String>` | « (facultatif) » |
| `complet:bool` | `bool` | Case |
| `complet:bool?` | `Option<bool>` | Oui, non, non renseigné |

> **Dans la vie.** Une case vide n'est pas un zéro. « Pages : 0 » ment. « Pages : non renseigné » dit la vérité.

## Créer les livres

Les auteurs existent depuis la leçon sur les dossiers. Un livre a un auteur :

```bash execute
fw generate resource Livre titre:text pages:int disponible:bool auteur:Auteur --module catalogue
fw migrate
```

La ressource visée par un lien se crée toujours **avant**. Sinon, `fw` s'arrête et le dit.

## Des séances, avec tous les autres types

```bash execute
fw generate resource Seance titre:text debut:datetime salle:text? complet:bool? affiche:file? \
  --module agenda \
  --label Seance=Séance --label seances=Séances --label debut=Début
fw migrate
```

```bash serveur
fw serve
```

Connectez-vous avec le compte administrateur, puis ouvrez `http://127.0.0.1:3000/agenda/pages/seances` et ajoutez une séance.

<!-- verifier
curl -sf -c ../moi.txt http://127.0.0.1:3000/api/v1/auth/connexion -H 'Content-Type: application/json' -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
curl -sf -b ../moi.txt http://127.0.0.1:3000/agenda/pages/seances/ajout | grep 'datetime-local'
curl -sf -b ../moi.txt http://127.0.0.1:3000/agenda/pages/seances/ajout | grep 'Début'
-->

| Option | Effet | Exemple |
|---|---|---|
| `--module` | Le module qui reçoit la ressource, créé au besoin | `--module agenda` |
| `--label` | Le texte montré, avec ses accents | `--label Seance=Séance` |
| `--plural` | Le pluriel employé dans les adresses | `--plural journaux` pour `Journal` |
| `--public` | Tout ouvrir à tout le monde, même l'écriture | Pour un essai, jamais en ligne |

Un nom sert au code, à la table et aux adresses : il s'écrit donc **sans accent**. `--label` rend les accents aux personnes.

## Ce que vous venez d'obtenir

| Adresse | Effet | Droit |
|---|---|---|
| `GET /api/v1/catalogue/livres` | Lister | `voir` |
| `POST /api/v1/catalogue/livres` | Ajouter | `ajouter` |
| `GET /api/v1/catalogue/livres/1` | Lire | `voir` |
| `PUT /api/v1/catalogue/livres/1` | Remplacer | `modifier` |
| `DELETE /api/v1/catalogue/livres/1` | Supprimer | `supprimer` |
| `/catalogue/pages/livres` | Les mêmes actions, en pages | Les mêmes droits |

Lister, lire, ajouter, modifier, supprimer : on résume cela par **CRUD**. L'administrateur a ces quatre droits, et les [donne à d'autres](/notions/comptes/). Une règle se change en haut de `adapters/http/livre.rs`, avec `READ`, `CREATE`, `UPDATE` et `DELETE`.

```bash requete
curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres -H 'Content-Type: application/json' \
  -d '{"titre":"Le fleuve","pages":320,"disponible":true,"auteur_id":1}'
```

```text attendu
"auteur":"Aya Mba"
```

Le numéro 1 est celui d'Aya Mba, ajoutée dans la leçon sur [le repository](/notions/repository/). Le lien `auteur` s'écrit `auteur_id` quand on envoie, et la réponse ajoute le nom. Vous évitez ainsi une deuxième question.

## Un tableau de bord

```bash execute
fw add dashboard
```

La page `/tableau-de-bord` montre une carte par ressource, avec son nombre de fiches. Chaque ressource créée plus tard s'y ajoutera seule.

> **Dans la vie.** Le tableau de bord d'une voiture ne fait pas avancer. Il montre l'essentiel d'un coup d'œil.

Une personne n'y voit que ce qu'elle a le droit de lire. La page se modifie dans `interface/templates/tableau_de_bord.html`. La leçon [Le tableau de bord](/notions/tableau-de-bord/) montre comment y ajouter ses propres chiffres.

## Ajouter un champ plus tard

La commande crée une ressource, elle ne la modifie pas ensuite : le code est à vous. Pour ajouter `langue` aux livres, on suit le trajet d'une demande :

1. `domain` : le champ dans `LivreContent`.
2. `adapters/persistence` : le champ dans `Model`, dans `row` et dans la conversion, puis une **nouvelle** migration.
3. `adapters/http` : le champ dans la réponse, dans la demande et dans leurs conversions.
4. Les pages : le champ dans `fill` et dans le gabarit.

Rust vous guide : tant qu'il manque un endroit, la compilation nomme le champ oublié. La leçon sur [l'ORM](/notions/orm/) montre la migration.

## L'erreur classique : du texte partout

`disponible:text`, puis « oui », « Oui », « OUI », « yes » dans la base. Plus aucun tri ne marche. Un type précis refuse la mauvaise valeur à l'entrée, quand la personne est encore là pour la corriger.

```bash requete
curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres -H 'Content-Type: application/json' \
  -d '{"titre":"Sans fin","pages":"beaucoup","disponible":"oui","auteur_id":1}'
```

```text attendu
"disponible":"valeur incorrecte"
"pages":"valeur incorrecte"
```

## Exercice : la fiche d'un adhérent

Écrivez la commande, sans la lancer, pour un adhérent qui a un nom, un téléphone facultatif, une adresse électronique différente pour chacun, une date d'inscription et une carte valable ou non. Les textes montrés ont leurs accents.

<details>
<summary>Voir la solution</summary>

```bash
fw generate resource Adherent nom:text "telephone:phone?" courriel:email,unique inscription:date valable:bool \
  --module lecteurs \
  --label Adherent=Adhérent --label adherents=Adhérents --label telephone=Téléphone
```

Le téléphone est un `phone`, pas un `int`. Il commence par zéro, et personne n'additionne des numéros de téléphone. `unique` empêche deux fiches pour la même personne.

</details>

```bash execute
git add --all
git commit --quiet --message "Ajouter les livres et les séances"
```

## À retenir

1. Un type précis est une règle gratuite.
2. Un attribut ajoute une promesse : `unique`, `min`, `max`, `default`.
3. `?` veut dire « peut rester vide », et vide n'est pas zéro.
4. Les noms sont sans accent, `--label` les rend aux personnes.
