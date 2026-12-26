+++
titre = "Comptes, groupes et droits"
resume = "Créer un compte, ouvrir une session, réunir des personnes en groupes et décider ce que chacune peut faire."
minutes = 50
+++

## Trois mots que l'on confond

> **Dans la vie.** À la bibliothèque, vous montrez une pièce d'identité une fois. On vous donne une carte. Ensuite, la carte suffit. Certaines cartes ouvrent aussi le bureau du personnel.

| Mot | Question | À la bibliothèque |
|---|---|---|
| **Authentification** | Qui êtes-vous ? | La pièce d'identité |
| **Session** | Est-ce encore vous ? | La carte |
| **Autorisation** | Avez-vous le droit ? | Les portes que la carte ouvre |

Un projet neuf a déjà les trois. Le [parcours du projet](/imbolo/comptes/) montre l'installation pas à pas. Ici, on regarde comment cela marche, et tout ce que l'on peut régler.

## La vie d'une session

```schema
De la connexion à la déconnexion
Demande : la personne envoie son adresse et son mot de passe
Contrôle : Imbolo compare avec l'empreinte rangée dans la base
Ticket : il tire un jeton au hasard et le met dans un cookie
Visites : le navigateur renvoie ce cookie à chaque demande
Départ : la session est effacée dans la base, le cookie ne vaut plus rien
```

Un **cookie** est une petite note que le navigateur garde et rapporte tout seul. Celui de la session ne contient ni nom, ni rôle, ni mot de passe : seulement un numéro impossible à deviner.

| Protection du cookie | Contre quoi |
|---|---|
| `HttpOnly` | Un script de la page ne peut pas le lire |
| `SameSite=Lax` | Il n'accompagne pas les formulaires d'un autre site |
| `Secure`, en ligne | Il ne voyage jamais sans chiffrement |
| Sept jours | Une carte perdue finit par expirer |

Le mot de passe, lui, n'est **jamais** rangé. La base garde une **empreinte** calculée avec Argon2id. On peut vérifier un mot de passe avec elle, pas le retrouver.

> **Dans la vie.** L'empreinte d'un pied dans le sable permet de reconnaître un pied. Elle ne permet pas d'en fabriquer un.

## Le premier compte

Une application neuve n'a aucun compte, et **l'inscription est fermée**. Il faut donc une première personne, qui créera les autres. C'est l'administrateur :

```bash
fw superuser
```

La commande demande une adresse, puis deux fois le mot de passe, sans l'afficher. Vous l'avez déjà employée dans la leçon sur [le repository](/notions/repository/). Si le compte existe, elle propose de lui donner le rôle `admin`, sans toucher à son mot de passe.

> **Dans la vie.** Le jour de l'ouverture, une seule personne a toutes les clés. C'est elle qui prépare les cartes des autres.

## Créer un compte et se connecter

```bash serveur
fw serve
```

Dans le navigateur, connectez-vous puis ouvrez `http://127.0.0.1:3000/administration/auth/comptes`. Par l'API, l'administrateur crée le compte d'une lectrice, et elle se connecte :

```bash requete
A=http://127.0.0.1:3000/api/v1/auth
curl -s -w ' %{http_code}\n' -b ../moi.txt $A/comptes -H 'Content-Type: application/json' \
  -d '{"email":"lectrice@example.org","password":"une-lectrice-du-quartier"}'
curl -s -c ../lectrice.txt $A/connexion -H 'Content-Type: application/json' \
  -d '{"email":"lectrice@example.org","password":"une-lectrice-du-quartier"}'
echo
curl -s -b ../lectrice.txt $A/moi
```

```text attendu
"id":2
201
"roles":[]
```

`-c` range le cookie dans un fichier, `-b` le renvoie. C'est exactement ce que fait un navigateur.

Une erreur ne dit pas si c'est l'adresse ou le mot de passe qui est faux. Sinon, n'importe qui pourrait savoir qui est inscrit chez vous.

```bash requete
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/api/v1/auth/connexion -H 'Content-Type: application/json' \
  -d '{"email":"lectrice@example.org","password":"mauvais"}'
```

```text attendu
401
```

## Toutes les adresses

Pour les personnes, les pages commencent par `/auth/pages` :

| Page | Pour |
|---|---|
| `/connexion` | Entrer |
| `/inscription` | Créer son compte soi-même, si l'inscription est ouverte |
| `/compte` | Voir son compte et sa sécurité |
| `/mot-de-passe` | Changer de mot de passe |
| `/mot-de-passe/oubli` | Le retrouver, avec l'[envoi de messages](/notions/messages/) |
| `/double-authentification` | Ajouter le téléphone |
| `/preferences` | Choisir sa langue et son fuseau |

Pour les programmes, l'API commence par `/api/v1/auth` :

| Demande | Pour | Qui |
|---|---|---|
| `POST /inscription` | Créer son compte, si l'inscription est ouverte | Tous |
| `POST /connexion` | Ouvrir une session | Tous |
| `POST /deconnexion` | La fermer | Tous |
| `GET /moi` | Savoir qui l'on est | Connecté |
| `PUT /mot-de-passe` | Le changer, avec `current` et `new` | Connecté |
| `GET /preferences`, `PUT /preferences` | Langue et fuseau | Connecté |
| `POST /mot-de-passe/oubli`, `POST /mot-de-passe/choix` | Le retrouver, avec l'envoi de messages | Tous |
| `POST /double-authentification`, puis `/activation` ou `/retrait` | Le [code du téléphone](/notions/connexion-sure/) | Connecté |
| `GET /externe` | Les [autres sites](/notions/connexion-sure/) proposés | Tous |
| `GET /externe/liaisons` | Ceux reliés à mon compte | Connecté |
| `POST /externe/google/liaison`, `POST /externe/google/retrait` | En relier un ou le retirer, avec `password` et `code` | Connecté |
| `GET /comptes`, `POST /comptes` | Lister les comptes, en créer un | `admin` |
| `PUT /comptes/2/roles` | Choisir ses groupes et ses rôles | `admin` |
| `PUT /comptes/2/droits` | Lui donner des droits à elle seule | `admin` |
| `GET /droits` | Lister tous les droits qui existent | `admin` |
| `GET /groupes`, `POST /groupes` | Lister les groupes, en créer un | `admin` |

Changer de mot de passe ferme toutes les sessions, sur tous les appareils. Si quelqu'un avait volé la carte, elle ne marche plus.

## Les droits et les groupes

Pour l'instant, la lectrice peut se connecter, mais elle ne voit aucun livre :

```bash requete
curl -s -o /dev/null -w '%{http_code}\n' -b ../lectrice.txt http://127.0.0.1:3000/api/v1/catalogue/livres
```

```text attendu
403
```

Trois mots suffisent pour comprendre pourquoi :

| Mot | Ce que c'est | Qui le définit |
|---|---|---|
| Un **droit** | Une seule action sur une seule chose : `catalogue.livres.voir` | Le code, dans la route |
| Un **groupe** | Un paquet de droits, donné à plusieurs personnes | L'administrateur |
| Le rôle **`admin`** | Tous les droits, et la gestion des comptes | `fw superuser`, ou un autre administrateur |

```schema
D'une personne à une action
La personne : la lectrice
Son groupe : bibliothecaires
Les droits du groupe : voir et ajouter des livres
La route : demande le droit « voir »
La réponse : oui, elle l'a par son groupe
```

> **Dans la vie.** À l'hôpital, on ne remet pas vingt clés à chaque infirmier. On donne la carte « infirmiers », qui ouvre vingt portes. Le jour où une porte s'ajoute, on change la carte, pas les personnes.

Un droit s'écrit en trois morceaux : le module, la ressource, l'action. `fw generate resource` en crée quatre : `voir`, `ajouter`, `modifier` et `supprimer`.

Créons un groupe, puis mettons-y la lectrice :

```bash requete
A=http://127.0.0.1:3000/api/v1
curl -s -b ../moi.txt $A/auth/groupes -H 'Content-Type: application/json' \
  -d '{"name":"bibliothecaires","permissions":["catalogue.livres.voir","catalogue.livres.ajouter"]}'
echo
curl -s -o /dev/null -b ../moi.txt -X PUT $A/auth/comptes/2/roles -H 'Content-Type: application/json' \
  -d '{"roles":["bibliothecaires"]}'
curl -s -o /dev/null -w 'lire %{http_code}\n' -b ../lectrice.txt $A/catalogue/livres
curl -s -o /dev/null -w 'supprimer %{http_code}\n' -b ../lectrice.txt -X DELETE $A/catalogue/livres/1
```

```text attendu
"name":"bibliothecaires"
lire 200
supprimer 403
```

Elle lit les livres, mais ne les supprime pas. Et elle n'a pas eu à se reconnecter : les droits sont relus à chaque demande.

### La même chose, sans écrire une commande

Avec le compte administrateur, ouvrez ces pages :

| Page | Ce que vous y faites |
|---|---|
| `/administration/auth/comptes` | Voir les personnes, en ajouter une |
| `/administration/auth/comptes/2` | Cocher ses groupes, et ses droits à elle seule |
| `/administration/auth/groupes` | Créer un groupe, cocher ses droits dans une grille |

La [leçon suivante](/notions/administration/) visite tout cet espace. Les cases viennent du code. Quand une route demande un droit nouveau, lancez `fw generate wiring` : il apparaît dans la grille.

### Montrer seulement ce qui est permis

| Où | Écriture |
|---|---|
| Une route | `Access::Permission("catalogue.livres.ajouter")` |
| Un gabarit | `{% if frame.can("catalogue.livres.ajouter") %}` |

La première est la serrure. La seconde évite de montrer un bouton qui serait refusé.

## Créer son propre rôle

Un groupe est aussi un **rôle**, un simple mot qu'une route peut demander. Le rôle `bibliothecaire`, au singulier, n'a besoin d'aucun droit : il ouvre une page faite pour ce métier.

```rust modifier interface/src/salles.rs
         .page("/reserve", Access::Role("admin"), reserve)
+        .page("/comptoir", Access::Role("bibliothecaire"), comptoir)
```

```rust modifier interface/src/salles.rs
+async fn comptoir(frame: Frame) -> Page<SallePage> {
+    let texte = "Les retours du jour sont ici.".to_owned();
+    salle(frame, "Comptoir", texte)
+}
+
 async fn etage(frame: Frame, Path(numero): Path<u8>) -> Result<Page<SallePage>> {
```

```bash serveur
fw serve
```

```bash requete
S=http://127.0.0.1:3000
curl -s -o /dev/null -w 'avant %{http_code}\n' -b ../lectrice.txt $S/comptoir
curl -s -b ../moi.txt -X PUT $S/api/v1/auth/comptes/2/roles -H 'Content-Type: application/json' \
  -d '{"roles":["bibliothecaire","bibliothecaires"]}'
echo
curl -s -o /dev/null -w 'après %{http_code}\n' -b ../lectrice.txt $S/comptoir
```

```text attendu
avant 403
"roles":["bibliothecaire","bibliothecaires"]
après 200
```

Elle n'a pas eu besoin de se reconnecter. Les rôles sont relus à chaque demande : les retirer agit donc aussi tout de suite.

| Code | Sens | À la porte |
|---|---|---|
| 401 | Je ne sais pas qui vous êtes | Pas de carte |
| 403 | Je sais qui vous êtes, et c'est non | Une carte qui n'ouvre pas cette porte |

La demande **remplace** la liste des rôles. Pour en ajouter un, envoyez aussi les anciens. Le rôle `admin` n'ouvre pas la porte `bibliothecaire` : chaque règle demande un rôle précis.

## « Mes » livres et non « les » livres

Un rôle dit quelle **sorte** de personne peut entrer. Il ne dit pas à qui appartient une fiche. Pour « chacun voit ses propres prêts », on range le numéro du compte avec la fiche, et on filtre avec l'identité :

```rust
async fn mes_prets(State(service): Service, personne: Identity) -> Result<Json<Vec<PretResponse>>> {
    let prets = service.de_la_personne(personne.id).await?;
    Ok(Json(prets.into_iter().map(Into::into).collect()))
}
```

Le numéro vient de `Identity`, donc de la session. S'il venait de l'adresse, comme `/prets?compte=2`, il suffirait de changer le 2 en 3 pour lire les prêts d'un autre. Cette faute est l'une des plus répandues sur le web.

Quand une personne demande la fiche d'une autre, répondez **404** et non 403 : elle n'a pas à savoir que cette fiche existe.

## Les réglages

Ils sont dans `modules/auth/src/lib.rs`, un fichier à vous :

| Réglage | Effet | Au départ |
|---|---|---|
| `open_registration` | Chacun peut s'inscrire | `false` |
| `issuer` | Nom montré dans l'application du téléphone | `"Application"` |
| `session` | Durée d'une session | 7 jours |
| `password_page` | Page ouverte par le lien d'un message | Celle d'Imbolo |

Et dans l'environnement :

| Variable | Effet |
|---|---|
| `FW_ADMIN_EMAIL`, `FW_ADMIN_PASSWORD` | Créent le premier administrateur à sa première connexion, là où l'on n'a pas de terminal |
| `FW_LOGIN_LIMIT` | Échecs permis par minute depuis une adresse, 20 au départ. Il vaut aussi pour les inscriptions |

### Connecté ne veut pas dire connu

`Access::Authenticated` demande seulement d'être connecté. Si vous ouvrez l'inscription, chacun peut se connecter, donc entrer. C'est pourquoi `fw` protège une ressource par des droits : une personne qui vient de s'inscrire n'en a aucun.

> **Dans la vie.** Une salle « réservée aux membres » dont la carte s'imprime toute seule à l'entrée est ouverte à tous.

| Votre application | Votre choix |
|---|---|
| Un outil interne, pour une équipe | Rien à changer |
| Un site ouvert, avec des fiches réservées à l'équipe | `open_registration: true`, et des droits pour l'équipe |
| Un site ouvert, où chacun a ses fiches | Filtrer avec `Identity`, comme plus haut |

## L'erreur classique : donner `admin` à tout le monde

Une collègue ne voit pas une page. On lui donne le rôle `admin`, et le problème disparaît. Elle peut maintenant supprimer tous les comptes, et un voleur de son mot de passe aussi. Cherchez plutôt **le** droit qui manque, et ajoutez-le à son groupe.

## Exercice : une bibliothèque ouverte à tous

Ouvrez les inscriptions, limitez la session à une journée et donnez le nom « Bibliothèque » au téléphone. Il faut importer `std::time::Duration`.

<details>
<summary>Voir la solution</summary>

```rust
fn settings() -> Settings {
    Settings {
        open_registration: true,
        issuer: "Bibliothèque",
        session: Duration::from_hours(24),
        ..Settings::default()
    }
}
```

`..Settings::default()` veut dire « et le reste comme d'habitude ». Si une version suivante ajoute un réglage, votre code continue à marcher.

</details>

```bash execute
cargo fmt --all
git add --all
git commit --quiet --message "Ajouter le comptoir des bibliothécaires"
```

## À retenir

1. Authentifier, c'est savoir qui. Autoriser, c'est savoir ce qu'il peut faire.
2. Le cookie porte un numéro au hasard, jamais une information.
3. Un droit est une action, un groupe est un paquet de droits, `admin` les a tous.
4. Les droits sont relus à chaque demande : les retirer agit tout de suite.
5. « Mes » données se filtrent avec `Identity`, jamais avec l'adresse.
