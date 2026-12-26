+++
titre = "Les fichiers"
resume = "Joindre une image ou un document, comprendre ce qui est vérifié et choisir où le ranger."
minutes = 25
+++

## Un paquet à la réception

> **Dans la vie.** À la réception, on pèse le colis, on regarde ce qu'il y a dedans, puis on colle **sa propre** étiquette. Celle de l'expéditeur dit « fleurs » ; ce n'est pas une preuve.

Un fichier arrive avec un nom et un type annoncés. Les deux peuvent mentir. Imbolo regarde les premiers octets, qui trahissent le vrai format.

| Ce qu'il reconnaît | Ce qu'il en fait |
|---|---|
| Image PNG, JPEG, GIF, WebP | Peut s'afficher dans la page |
| PDF | Se télécharge |
| Tout le reste | Se télécharge, comme un fichier inconnu |

## Un champ `file`

La leçon sur les champs a donné une affiche à chaque séance : `affiche:file?`. Ce type est toujours facultatif, car on envoie le fichier **après** avoir créé la fiche :

```schema
Deux envois
La fiche : titre, date, salle. Elle reçoit un numéro
Le fichier : envoyé à l'adresse de ce numéro
Ensuite : on le remplace ou on le retire, sans toucher à la fiche
```

Si l'envoi du fichier échoue, la fiche est déjà sauvée. Personne ne remplit deux fois le formulaire.

| Demande | Effet | Droit |
|---|---|---|
| `GET …/seances/1` | `affiche` : nom, type, taille, ou `null` | Lecture |
| `GET …/seances/1/fichiers/affiche` | Le contenu | Lecture |
| `PUT …/seances/1/fichiers/affiche?name=x.png` | Ajouter ou remplacer | Écriture |
| `DELETE …/seances/1/fichiers/affiche` | Retirer | Écriture |

Dans les pages, la colonne « Affiche » mène à un écran qui montre, remplace ou retire le fichier.

## Essayer

```bash serveur
fw serve
```

On fabrique une minuscule image, puis on l'envoie :

```bash requete
A=http://127.0.0.1:3000/api/v1/agenda/seances
curl -sf -o /dev/null -b ../moi.txt $A -H 'Content-Type: application/json' \
  -d '{"titre":"Contes du soir","debut":"2027-02-05T18:00:00Z"}'
printf '\x89PNG\r\n\x1a\n0000' > ../affiche.png
curl -s -b ../moi.txt -X PUT -H 'Content-Type: application/octet-stream' \
  --data-binary @../affiche.png "$A/1/fichiers/affiche?name=affiche.png"
curl -s -b ../moi.txt $A/1
```

```text attendu
"affiche":{"name":"affiche.png","media_type":"image/png"
```

### Lire cet envoi

| Morceau | Ce qu'il fait |
|---|---|
| `printf '\x89PNG…'` | Écrit les huit octets par lesquels commence toute image PNG |
| `-X PUT` | Pose le fichier à cette adresse, ou remplace celui qui s'y trouve |
| `--data-binary @…` | Envoie le fichier tel quel, sans toucher à un seul octet |
| `application/octet-stream` | « Voici des octets. » Imbolo cherche lui-même de quel format il s'agit |
| `?name=affiche.png` | Le nom à montrer. Il ne sert pas à choisir le type |

La réponse à la dernière demande contient `media_type`. Personne ne l'a envoyé : il a été trouvé dans le contenu.

Maintenant, une page web déguisée en image :

```bash requete
A=http://127.0.0.1:3000/api/v1/agenda/seances/1/fichiers/affiche
curl -s -b ../moi.txt -X PUT -H 'Content-Type: application/octet-stream' \
  -d '<script>alert(1)</script>' "$A?name=photo.png"
curl -s -D - -b ../moi.txt $A | grep -iE 'content-type|disposition|policy'
```

```text attendu
application/octet-stream
attachment
sandbox
```

Le nom disait « photo ». Le contenu dit autre chose : le fichier se télécharge et ne s'exécute jamais dans votre site.

| En-tête de la réponse | Ce qu'il demande au navigateur |
|---|---|
| `Content-Type: application/octet-stream` | N'essaie pas de comprendre ce fichier |
| `Content-Disposition: attachment` | Propose de l'enregistrer, ne l'ouvre pas dans la page |
| `Content-Security-Policy: … sandbox` | Si tu l'ouvres quand même, n'exécute rien |

Trois protections pour un seul danger. Si l'une est oubliée par un vieux navigateur, les deux autres restent.

## Où sont-ils rangés ?

Dans la base du module, à côté des fiches.

| Avantage | Conséquence |
|---|---|
| Une seule sauvegarde contient tout | La base grossit |
| Supprimer la fiche supprime le fichier | |
| Aucun dossier à partager entre deux serveurs | |

C'est un bon choix pour des affiches, des photos de profil, des factures. Pour des milliers de vidéos, il faut un stockage fait pour cela.

Ce choix se cache derrière un trait, `FileStore`, à quatre gestes :

| Geste | Sens |
|---|---|
| `describe` | Un `FileInfo` : nom, type et taille, sans lire le contenu |
| `read` | Le contenu |
| `write` | Ajouter ou remplacer |
| `remove` | Retirer |

Changer de rangement, c'est écrire un autre `FileStore`. Le service, l'API et les pages ne le savent pas. C'est aussi là que l'on ajoute une règle, comme « seulement des images » : la leçon [Recevoir des fichiers](/imbolo/fichiers/) la construit pas à pas.

## Les limites

| Limite | Au départ | Réglage |
|---|---|---|
| Taille | 5 Mio | `FW_FILE_LIMIT`, en octets |
| Nombre | Un par champ `file` | Un champ par fichier, ou une ressource de plus |

Pour **plusieurs** photos par séance, pensez aux relations : une ressource `Photo`, avec `seance:Seance` et `image:file?`. Un vers plusieurs, comme les livres d'un auteur.

Un serveur frontal a souvent sa propre limite. Si 5 Mio passent chez vous et pas en ligne, regardez de ce côté.

## L'erreur classique : croire l'extension

`if nom.ends_with(".png")` laisse entrer n'importe quoi. Employez `file.info.is_image()`, qui regarde le contenu.

Deuxième piège : se servir du nom reçu comme d'un chemin. `../../secret` est un nom valable. Imbolo n'en garde que la dernière partie, et seulement pour l'afficher.

## Exercice : une pièce justificative

Un lecteur envoie un justificatif de domicile, en PDF. Quels sont les deux dangers, et que faites-vous ?

<details>
<summary>Voir la solution</summary>

1. **Qui peut le lire ?** Celles qui ont le droit « voir » de cette fiche. C'est un document privé : donnez ce droit au seul groupe qui vérifie les justificatifs, pas à tous les bibliothécaires.
2. **Que contient-il ?** Un PDF peut être piégé. Imbolo le fait télécharger sans l'ouvrir, mais ne cherche pas de virus. Si un collègue l'ouvre, un antivirus doit passer avant.

Et une question de plus : combien de temps le garder ? Un justificatif vérifié n'a plus de raison d'être là. Le retirer est la meilleure protection.

</details>

## À retenir

1. La fiche d'abord, le fichier ensuite.
2. Le contenu dit le type. Le nom ne prouve rien.
3. Plusieurs fichiers, c'est une ressource de plus.
4. Les droits du fichier sont ceux de la fiche.
