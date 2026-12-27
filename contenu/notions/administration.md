+++
titre = "L'espace d'administration"
resume = "Gérer les données, les comptes et les droits sans écrire un écran, puis présenter chaque rubrique à sa façon."
minutes = 35
+++

## Deux portes pour un même lieu

> **Dans la vie.** Une bibliothèque a une entrée pour les lecteurs, avec des affiches et des fauteuils. Elle a aussi une porte de service. Derrière, il y a des étagères, un registre et un trousseau de clés. Les livres sont les mêmes des deux côtés.

| Porte | Pour qui | Adresse | On y vient pour |
|---|---|---|---|
| Les pages | Les visiteurs | `/catalogue/pages/livres` | Regarder, chercher |
| L'administration | Le personnel | `/administration` | Ajouter, corriger, donner des droits |

L'administration est déjà dans votre projet : `fw new` l'a créée avec les comptes. Un projet plus ancien la reçoit avec `fw add auth`, puis `fw add admin`.

## Y entrer

```bash serveur
fw serve
```

Ouvrez `http://127.0.0.1:3000/administration` et connectez-vous avec le compte de l'administrateur.

```bash requete
S=http://127.0.0.1:3000/administration
curl -s -o /dev/null -w 'administratrice %{http_code}\n' -b ../moi.txt $S
curl -s -o /dev/null -w 'lectrice %{http_code}\n' -b ../lectrice.txt $S
```

```text attendu
administratrice 200
lectrice 403
```

La lectrice a une carte, mais pas celle qui ouvre la porte de service. Cette porte a son propre droit : `administration.ouvrir`.

## Visiter l'espace

| Endroit | Ce que vous y trouvez |
|---|---|
| À gauche | Une rubrique par ressource, rangée par module |
| En haut d'une liste | La recherche, et les filtres si la ressource en a |
| Le titre d'une colonne | Un clic trie, un second clic inverse |
| Sous la liste | Les numéros de page, vingt éléments à la fois |
| En bas à gauche | Votre compte, le site, le thème clair ou sombre, la sortie |

Personne n'a écrit ces écrans. D'où viennent-ils ?

```schema
Comment naît un écran d'administration
La ressource : ses champs et leurs règles, dans votre code
fw : relit ce code et le décrit
L'écran : une saisie par champ, une colonne par valeur
L'API : reçoit la demande, comme d'habitude
Les règles : vérifient le droit, puis les valeurs
La base : garde le résultat
```

L'administration n'a **aucun passage secret** vers la base. Elle demande à l'API, avec la session de la personne. Une règle écrite dans le métier vaut donc aussi ici.

| Dans votre code | Dans l'écran |
|---|---|
| Un champ `text` | Une ligne à remplir |
| Un champ `choice` | Une liste de choix |
| Un champ `datetime` | Un calendrier et une heure |
| Un lien vers un auteur | Une liste d'auteurs |
| Un champ `file` | L'envoi du fichier, et son image |

Après un changement de champ, lancez `fw generate wiring` : l'écran suit.

## Présenter une rubrique

Au départ, une liste montre les cinq premiers champs, dans l'ordre du code. Le fichier `interface/src/administration.rs` vous appartient : il sert à choisir.

```rust fichier interface/src/administration.rs
//! Présentation de l'espace d'administration.

use imbolo_admin::{Icon, Settings};

/// Réglages lus au démarrage.
pub fn settings() -> Settings {
    Settings::new()
        .title("Bibliothèque de quartier")
        .resource("catalogue.livres", |livres| {
            livres
                .icon(Icon::Book)
                .columns(&["titre", "auteur_id", "disponible"])
                .section("Le livre", &["titre", "auteur_id"])
        })
}
```

| Réglage | Effet | Sans lui |
|---|---|---|
| `title` | Le nom en haut de l'espace | Le nom du projet |
| `icon` | Le dessin de la rubrique | Choisi d'après le titre |
| `columns` | Les colonnes de la liste, la première ouvre l'élément | Les cinq premiers champs |
| `section` | Un titre au-dessus de quelques champs du formulaire | Un seul groupe |
| `choice` | Le mot montré pour chaque valeur d'un choix | La valeur, avec une majuscule |
| `alert` | Les valeurs qui attendent une action, en ocre | Aucune |

`"catalogue.livres"` se lit « module, puis ressource », comme dans un droit. Les noms de champs sont ceux du code, sans accent. Si l'un d'eux est faux, un avertissement le nomme au démarrage.

```bash serveur
fw serve
```

```bash requete
S=http://127.0.0.1:3000/administration
curl -s -b ../moi.txt $S/catalogue/livres | grep -o '<title>.*</title>'
curl -s -b ../moi.txt $S/catalogue/livres | grep -q 'Le fleuve' && echo 'Le fleuve est dans la liste'
```

```text attendu
Bibliothèque de quartier
Le fleuve est dans la liste
```

## Donner une partie des clés

Une bibliothécaire doit corriger les livres, sans toucher aux comptes. Deux familles de droits suffisent :

| Droits de la personne | Ce qu'elle voit |
|---|---|
| Aucun | Un refus |
| `administration.ouvrir` | L'accueil, sans rubrique |
| Et `catalogue.livres.voir` | La liste des livres, sans bouton |
| Et `catalogue.livres.modifier` | Le formulaire d'un livre |
| Le rôle `admin` | Tout, avec les comptes et les groupes |

La lectrice est déjà dans le groupe `bibliothecaires`, qui voit et ajoute des livres. Ajoutons la clé de la porte à ce groupe :

```bash requete
S=http://127.0.0.1:3000
curl -s -o /dev/null -w 'droits %{http_code}\n' -b ../moi.txt -X PUT $S/api/v1/auth/groupes/bibliothecaires/droits \
  -H 'Content-Type: application/json' \
  -d '{"permissions":["administration.ouvrir","catalogue.livres.voir","catalogue.livres.ajouter"]}'
curl -s -o /dev/null -w 'les livres %{http_code}\n' -b ../lectrice.txt $S/administration/catalogue/livres
curl -s -o /dev/null -w 'les comptes %{http_code}\n' -b ../lectrice.txt $S/administration/auth/comptes
```

```text attendu
les livres 200
les comptes 403
```

À l'écran, la même chose se fait dans « Comptes et droits », puis « Groupes » : une ligne par ressource, une colonne par action, des cases à cocher.

## Une rubrique que l'on regarde sans la toucher

Certaines fiches ne doivent jamais être écrites à la main. Un ticket de caisse, par exemple : le modifier après coup fausserait les comptes.

Dans le code d'une ressource, quatre constantes disent qui peut faire quoi : `READ`, `CREATE`, `UPDATE` et `DELETE`. Si vous retirez les routes d'écriture et leurs constantes, l'action **n'existe plus**. L'administration montre alors la liste et les fiches, sans aucun bouton, même à l'administrateur.

La [boutique témoin]({{imbolo}}/blob/v{{version}}/examples/boutique/README.md) procède ainsi pour ses commandes : elles naissent d'un achat, jamais d'un formulaire du personnel.

## Agir sur plusieurs éléments d'un coup

> **Dans la vie.** Pour vider un rayon, on pose les livres sur un chariot. Avant de partir, on relit la pile une dernière fois.

Chaque ligne a une case. Cochez-en une, et les boutons permis apparaissent :

| Bouton | Droit nécessaire | Exemple |
|---|---|---|
| « Modifier la sélection » | `modifier` | Dix livres partent en réparation : tous deviennent indisponibles |
| « Supprimer la sélection » | `supprimer` | Dix fiches en double disparaissent |


```schema
Un chariot de livres
Cocher : on choisit les lignes
Relire : une page montre toute la sélection
Enregistrer ou confirmer : l'API reçoit chaque élément, l'un après l'autre
Résultat : la liste, ou la raison de chaque refus
```

Un refus n'arrête pas les autres. Un auteur dont un livre est encore au catalogue reste en place, et la page explique pourquoi. Les auteurs sans livre, eux, sont bien partis.

La modification concerne les champs où l'on **choisit** : un oui ou non, ou une valeur dans une liste, comme un état. Donner le même titre à dix livres n'aurait pas de sens. Chaque champ propose d'abord « Ne pas changer », et tout ce que vous ne touchez pas garde sa valeur.

Essayons avec le livre 1, comme le ferait le bouton :

```bash requete
S=http://127.0.0.1:3000
groupe() { curl -s -o /dev/null -w '%{http_code}\n' -b ../moi.txt $S/administration/catalogue/livres/modification-groupee -H "Origin: $S" -d "$1"; }
groupe 'id=1&disponible='
groupe 'id=1&disponible=false'
curl -s -b ../moi.txt $S/api/v1/catalogue/livres/1
groupe 'id=1&disponible=true'
```

```text attendu
422
303
"titre":"Le fleuve"
"disponible":false
303
```

422 : aucune valeur n'était choisie, rien n'est parti. 303 : c'est enregistré, retour à la liste.

## Savoir qui a fait quoi

Un livre a changé de titre, et personne ne s'en souvient. Le registre répond. Il note chaque ajout, modification et suppression d'une personne connectée, **par n'importe quelle porte** :

```schema
Une ligne dans le registre
La personne agit : dans l'administration, une page, un client ou l'API
La règle d'accès : elle sait qui est cette personne
Le service : il sait ce qui a changé
Le registre : une ligne, seulement si l'action a réussi
```


| Où regarder | Ce que l'on y lit | Qui peut le lire |
|---|---|---|
| « Historique », sur la fiche d'un élément | Les actions sur cet élément | Le personnel qui a le droit `voir` sur cette rubrique |
| « Journal », dans « Comptes et droits » | Toutes les actions | Le rôle `admin` |
| « Reprendre », à l'accueil | Vos quatre derniers éléments | Vous |

Une ligne donne la personne, le moment, l'action et le **nom** des champs changés. Elle ne donne jamais leur valeur : un registre qui recopie des numéros de téléphone devient lui-même un secret à garder.

<!-- verifier
S=http://127.0.0.1:3000/administration
curl -sf -b ../moi.txt $S/catalogue/livres/1/historique | grep '<h1>Historique'
curl -sf -b ../moi.txt $S/auth/journal | grep '<h1>Journal'
curl -sf -b ../moi.txt $S/catalogue/livres | grep 'name="id"'
-->

Vérifions avec une demande envoyée directement à l'API, sans passer par l'administration :

```bash requete
A=http://127.0.0.1:3000/api/v1
curl -s -o /dev/null -w 'ajout %{http_code}\n' -b ../moi.txt $A/catalogue/auteurs \
  -H 'Content-Type: application/json' -d '{"nom":"Fiche en double","naissance":null}'
curl -s -b ../moi.txt "$A/auth/journal?resource=catalogue.auteurs&size=1"
```

```text attendu
ajout 201
"action":"ajout"
"title":"Fiche en double"
```

Une ligne est effacée après un an. Pour la garder trois mois, par exemple, ajoutez une ligne aux réglages de `modules/auth/src/lib.rs` :

```rust
journal: std::time::Duration::from_hours(90 * 24),
```

Deux limites à connaître :

1. Sans personne connectée, rien n'est noté : une tâche de nuit ou `fw demo` ne laisse pas de ligne.
2. Le registre aide à comprendre. Ce n'est pas une preuve : qui a la clé de la base peut le modifier.

Sur la fiche d'un compte, « Supprimer » le retire avec ses sessions et ses droits. Vous ne pouvez pas supprimer le vôtre, ni le dernier administrateur : la porte resterait fermée pour tout le monde.

## L'erreur classique : en faire le site

L'administration est commode, et l'on est tenté d'y envoyer ses clients. Elle montre pourtant vos champs tels qu'ils sont rangés, avec des mots de métier. Vos visiteurs cherchent un livre, pas une ligne de table. Gardez la porte de service au personnel, et soignez les [pages](/notions/gabarits/) pour les autres.

## Exercice : la rubrique des séances

Pour les séances, montrez le titre, le début et la salle dans la liste. Dans le formulaire, réunissez le début et la salle sous le titre « Quand et où ».

<details>
<summary>Voir la solution</summary>

```rust modifier interface/src/administration.rs
                 .section("Le livre", &["titre", "auteur_id"])
         })
+        .resource("agenda.seances", |seances| {
+            seances
+                .icon(Icon::Calendar)
+                .columns(&["titre", "debut", "salle"])
+                .section("Quand et où", &["debut", "salle"])
+        })
```

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/administration/agenda/seances/ajouter | grep 'Quand et où'
-->

Les champs sans section restent en haut du formulaire.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Présenter les livres et les séances dans l'administration"
```

## À retenir

1. Une ressource, une rubrique, sans écrire un écran.
2. L'administration passe par l'API : les règles et les droits restent les mêmes.
3. `administration.ouvrir` ouvre la porte, puis chaque rubrique a sa propre clé.
4. `interface/src/administration.rs` choisit les colonnes, les titres et les dessins.
5. Une action groupée se relit avant de partir.
6. Le journal garde qui a fait quoi, quelle que soit la porte, sans jamais recopier les valeurs.
