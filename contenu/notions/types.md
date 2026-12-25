+++
titre = "Décrire une entité complète"
resume = "Une fiche de membre avec seize champs différents : choisir chaque type, ajouter les attributs, comprendre ce qui est créé et écrire ses propres règles."
minutes = 60
+++

## Le modèle, l'entité et les champs

> **Dans la vie.** Une mairie imprime un formulaire d'inscription. Avant l'impression, quelqu'un décide de chaque case : sa place, ce que l'on y écrit, si elle est obligatoire, et ce qui est refusé au guichet.

Trois mots reviennent toujours :

| Mot | Sens | Dans la vie |
|---|---|---|
| **Entité** | Une chose que l'application garde : un membre, un livre | Le formulaire vierge |
| **Champ** | Une information de cette chose : son nom, sa date | Une case du formulaire |
| **Attribut** | Une précision sur un champ : unique, minimum, valeur de départ | La petite note sous la case |

La leçon sur [les champs](/notions/champs/) a créé des fiches simples. Ici, on construit une fiche riche, et on regarde chaque case de près.

## Lire l'écriture d'un champ

Un champ s'écrit toujours dans le même ordre :

```schema
parts:int?,min=1,max=10
Le nom : parts, sans accent ni espace
Le type : int, un nombre entier
Facultatif : le point d'interrogation, si la case peut rester vide
Les attributs : min=1 et max=10, séparés par des virgules
```

Il n'y a **pas d'espace** à l'intérieur. L'espace sépare un champ du suivant.

## Tous les types

| Type | Pour | Ce qu'il refuse | Dans le formulaire |
|---|---|---|---|
| `text` | Un nom, un titre | Le vide, plus de 255 caractères | Une ligne |
| `longtext` | Une présentation, un article | Plus de 10 000 caractères | Plusieurs lignes |
| `email` | Une adresse électronique | `aya`, `aya@` | Clavier avec `@` |
| `url` | L'adresse d'une page | Ce qui n'est pas `http` ou `https` | Clavier avec `/` |
| `phone` | Un téléphone | Des lettres, moins de 6 chiffres | Clavier de téléphone |
| `color` | Une couleur | Ce qui n'est pas `#0f5c4a` | Sélecteur, ou texte si facultatif |
| `slug` | Un nom dans une adresse : `aya-mba` | Majuscules, accents, espaces | Une ligne |
| `choice=a/b/c` | Une valeur parmi quelques-unes | Une valeur hors de la liste | Liste déroulante |
| `int` | Une quantité, une note | Une virgule, des lettres | Nombre |
| `decimal` | Un prix, un poids | Trop de chiffres après la virgule | Nombre à virgule |
| `bool` | Oui ou non | Autre chose | Case à cocher |
| `date` | Un jour | Le 31 février | Calendrier |
| `time` | Une heure | `25:00` | Heure |
| `datetime` | Un moment précis | Un moment sans fuseau | Calendrier et heure |
| `Quartier` | Un lien vers une autre entité | Un élément absent | Liste de choix |
| `file?` | Une image, un document | Un fichier trop gros ou d'un autre genre | Une page d'envoi |

Pour hésiter moins longtemps, posez trois questions :

1. **Vais-je calculer avec ?** Oui : `int` ou `decimal`. Un code postal ne s'additionne pas, c'est un `text`.
2. **Les valeurs possibles sont-elles connues d'avance ?** Oui et elles ne bougent pas : `choice`. Oui, mais une personne en ajoutera : une autre entité et un lien.
3. **Existe-t-il un type plus précis que `text` ?** Prenez-le. Il contrôle à votre place.

## Tous les attributs

| Attribut | Ce qu'il promet | Exemple | Avec quels types |
|---|---|---|---|
| `unique` | Pas deux fiches avec la même valeur | `courriel:email,unique` | Textes courts, `int`, liens |
| `index` | Les recherches exactes et les tris restent rapides | `arrivee:datetime,index` | Presque tous |
| `min`, `max` sur un nombre | La valeur reste entre deux limites | `parts:int,min=1,max=10` | `int`, `decimal` |
| `min`, `max` sur un texte | Le nombre de **caractères** reste entre deux limites | `nom:text,min=2,max=80` | `text`, `longtext`, `slug` |
| `scale` | Le nombre de chiffres après la virgule, deux sinon | `poids:decimal,scale=3` | `decimal` |
| `default` | La valeur déjà écrite dans le formulaire d'ajout | `actif:bool,default=true` | La plupart |

Le même mot, `min`, compte donc des unités pour un nombre et des caractères pour un texte. `min=2` refuse le nombre 1, et refuse aussi le nom « A ».

## Créer l'entité

La bibliothèque veut un annuaire de ses membres. Faisons l'essai sur une branche, avec une base à part. Le quartier vient d'abord, car le membre le désigne :

```bash execute
git switch --quiet --create essai-types
fw generate resource Quartier nom:text,unique --module annuaire
```

Puis le membre. Une barre oblique inverse à la fin d'une ligne veut dire « la commande continue ». Les guillemets empêchent le terminal de comprendre le `?` à sa façon.

```bash execute
fw generate resource Membre --module annuaire \
  nom:text,min=2,max=80 \
  pseudo:slug,unique \
  courriel:email,unique \
  "telephone:phone?" \
  "site:url?" \
  "presentation:longtext?,max=2000" \
  categorie:choice=lecteur/animateur/partenaire,default=lecteur \
  parts:int,min=1,max=10,default=1 \
  cotisation:decimal,min=0,default=12.50 \
  "naissance:date?" \
  "rappel:time?" \
  arrivee:datetime,index \
  "couleur:color?" \
  actif:bool,default=true \
  quartier:Quartier \
  "portrait:file?" \
  --label telephone=Téléphone --label presentation=Présentation \
  --label categorie=Catégorie --label arrivee=Arrivée \
  --hint "cotisation=En euros, pour une année"
```

## Lire la commande, case par case

| Champ | Pourquoi ce choix |
|---|---|
| `nom:text,min=2,max=80` | Un nom d'une lettre est une faute de frappe, un nom de 300 lettres aussi |
| `pseudo:slug,unique` | Il servira dans une adresse, comme `/membres/aya-mba`. Deux personnes ne peuvent pas avoir la même adresse |
| `courriel:email,unique` | Une adresse correcte, et une seule fiche par adresse |
| `telephone:phone?` | Tout le monde n'en donne pas. `+33` et le premier zéro sont gardés, ce qu'un `int` perdrait |
| `site:url?` | `http` ou `https` seulement. Un lien piégé comme `javascript:…` est refusé |
| `presentation:longtext?,max=2000` | Plusieurs lignes, sans laisser quelqu'un coller un roman |
| `categorie:choice=…` | Trois valeurs connues. Personne n'écrira « Lectrice », « lecteur » et « LECTEUR » |
| `parts:int,min=1,max=10` | On compte des parts entières, jamais zéro |
| `cotisation:decimal,min=0` | De l'argent : exact, jamais négatif |
| `naissance:date?` | Un jour, sans heure. Facultatif, car c'est une donnée personnelle |
| `rappel:time?` | Une heure sans jour : « chaque matin à 9 h 30 » |
| `arrivee:datetime,index` | Un moment précis. On triera souvent par arrivée, d'où l'index |
| `couleur:color?` | La couleur de sa carte |
| `actif:bool,default=true` | Un nouveau membre est actif : la case est déjà cochée |
| `quartier:Quartier` | On choisit dans une liste, et le nom du quartier n'est écrit qu'une fois |
| `portrait:file?` | Toujours facultatif : la fiche est créée d'abord, l'image ensuite |

`--label` donne le texte montré, avec ses accents. `--hint` ajoute une aide sous le libellé.

## Ce que chaque attribut a écrit

Un attribut agit à plusieurs endroits à la fois. Suivons `courriel:email,unique` :

```schema
Le trajet d'un attribut
Le métier : vérifie que l'adresse a un nom, un @ et un domaine
La base : un index unique refuse la même adresse deux fois
L'API : la documentation annonce le format email
La page : le champ demande un clavier avec @
Le client : le même contrôle, sans le réécrire
Les tests : une adresse en double doit donner 409
```

### Dans le métier

Ouvrez `modules/annuaire/src/domain/membre.rs`. La fonction `errors` contient une ligne par règle :

```rust
let mut check = imbolo_runtime::rule::Check::new();
check.text("nom", self.nom.as_str()).required().minimum(2).maximum(80);
check.text("courriel", self.courriel.as_str()).required().maximum(254).email();
check.number("parts", self.parts).minimum(1).maximum(10);
check.decimal("cotisation", self.cotisation).minimum(0);
check.errors()
```

Elle se lit comme une phrase : « le nom est obligatoire, il a deux caractères au minimum et quatre-vingts au maximum ». Rien n'est caché : pour changer une limite, changez le nombre ici.

### En Rust

| Vous avez écrit | Rust reçoit |
|---|---|
| `text`, `email`, `slug`, `choice`… | `String` |
| `phone?` | `Option<String>` : un texte, ou rien |
| `int` | `i64` |
| `decimal` | `Decimal<2>`, un nombre exact |
| `bool` | `bool` |
| `date`, `time`, `datetime` | `Date`, `Time`, `Instant` |
| `Quartier` | `quartier_id: i64` |

`Option` oblige à penser au cas vide. Rust refuse de compiler un code qui l'oublie.

### Dans la base

| Type | Colonne |
|---|---|
| `text`, `email`, `phone`, `slug`, `choice` | Texte court |
| `longtext` | Texte long |
| `decimal` | Entier : `12.50` est rangé `1250` |
| `datetime` | Date et heure en UTC |
| `Quartier` | Le numéro du quartier, et une clé étrangère |

## Essayer

```bash execute
mkdir ../types
FW_DATA_DIR=../types fw migrate
```

```bash serveur
FW_DATA_DIR=../types FW_ADMIN_EMAIL=moi@example.org FW_ADMIN_PASSWORD='un-essai-sur-ma-machine' fw serve
```

Connectez-vous, ajoutez un quartier dans `http://127.0.0.1:3000/annuaire/pages/quartiers`, puis ouvrez `http://127.0.0.1:3000/annuaire/pages/membres/ajout`. Sans une ligne de code de votre part :

1. La catégorie est une liste, déjà placée sur « Lecteur ».
2. La cotisation contient `12.50`, avec votre aide au-dessus.
3. « Actif » est coché.
4. Les champs avec `?` portent la mention « (facultatif) ».

### Une fiche pleine d'erreurs

Envoyons exprès de mauvaises valeurs à l'API :

```bash requete
A=http://127.0.0.1:3000/api/v1
curl -s -o /dev/null -c ../types.txt $A/auth/connexion -H 'Content-Type: application/json' \
  -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
curl -s -o /dev/null -b ../types.txt $A/annuaire/quartiers -H 'Content-Type: application/json' -d '{"nom":"Rive droite"}'
curl -s -w ' %{http_code}\n' -b ../types.txt $A/annuaire/membres -H 'Content-Type: application/json' -d '{
  "nom":"A", "pseudo":"Aya Mba", "courriel":"aya", "telephone":"douze", "site":"javascript:alert(1)",
  "categorie":"pirate", "parts":50, "cotisation":"-5",
  "arrivee":"2027-01-05T09:00:00Z", "couleur":"vert", "actif":true, "quartier_id":1}'
```

```text attendu
"categorie":"choisir une valeur proposée"
"cotisation":"0 au minimum"
"couleur":"écrire une couleur comme #0f5c4a"
"courriel":"écrire une adresse comme nom@example.org"
"nom":"2 caractères au minimum"
"parts":"10 au maximum"
"pseudo":"écrire des minuscules, des chiffres et des tirets, comme mon-article"
"site":"écrire une adresse comme https://example.org"
"telephone":"écrire un numéro comme +33 1 23 45 67 89"
422
```

Neuf erreurs, neuf explications, en une seule réponse. La personne corrige tout d'un coup.

### Une fiche correcte, puis son double

```bash requete
fiche() { echo "{\"nom\":\"Aya Mba\",\"pseudo\":\"$1\",\"courriel\":\"$2\",\"telephone\":\"+33 1 23 45 67 89\",\"categorie\":\"lecteur\",\"parts\":2,\"cotisation\":\"12.50\",\"rappel\":\"09:30\",\"arrivee\":\"2027-01-05T09:00:00Z\",\"actif\":true,\"quartier_id\":1}"; }
ajouter() { curl -s -w ' %{http_code}\n' -b ../types.txt http://127.0.0.1:3000/api/v1/annuaire/membres -H 'Content-Type: application/json' -d "$1"; }
ajouter "$(fiche aya-mba aya@exemple.fr)"
ajouter "$(fiche autre-aya aya@exemple.fr)"
```

```text attendu
"cotisation":"12.50"
"quartier":"Rive droite"
201
"courriel":"cette valeur existe déjà"
409
```

La première est acceptée. La deuxième a un autre pseudo, mais la même adresse : **409**, et le champ fautif est nommé. Les champs facultatifs que nous n'avons pas envoyés sont simplement vides.

<!-- verifier
P=http://127.0.0.1:3000/annuaire/pages/membres
curl -sf -b ../types.txt $P/ajout > ../types.html
grep 'type="email"' ../types.html
grep '<textarea id="presentation"' ../types.html
grep '<option value="lecteur" selected' ../types.html
grep 'value="12.50"' ../types.html
grep 'En euros, pour une année' ../types.html
grep 'checked' ../types.html
-->

> **Dans la vie.** Deux guichets vendent la dernière place du même concert. Chacun regarde sa feuille et répond « libre ». Il faut une seule liste, tenue par une seule personne. Pour `unique`, cette personne est la base.

## L'argent : pourquoi pas un nombre ordinaire ?

Un ordinateur compte en base deux. Il ne sait pas écrire `0,1` exactement, comme nous ne savons pas finir d'écrire un tiers en chiffres. `0.1 + 0.2` donne `0.30000000000000004`.

`decimal` compte des centimes entiers et ne pose la virgule qu'à l'affichage. Il est donc exact :

```rust
use imbolo_runtime::decimal::Decimal;

let cotisation: Decimal<2> = "12,50".parse()?;
let total = cotisation.checked_mul(2);
assert_eq!(total, Some("25.00".parse()?));
```

| À savoir | Explication |
|---|---|
| Dans le JSON, il est entre guillemets : `"12.50"` | JavaScript arrondirait un nombre |
| `12,50` et `12.50` sont lus | Une personne française écrit une virgule |
| `12.505` est refusé | Imbolo n'arrondit jamais en silence |
| `checked_mul` rend une `Option` | Un résultat trop grand donne `None`, jamais un faux total |

## Valeur de départ n'est pas valeur automatique

`default` remplit le **formulaire d'ajout**. La personne la voit et peut la changer. L'API, elle, ne devine rien : si un programme oublie `categorie`, sa demande est refusée.

Pourquoi cette sévérité ? Imaginez un programme qui modifie une fiche et oublie `actif`. Avec une valeur automatique, un membre suspendu redeviendrait actif sans que personne ne l'ait demandé.

## Écrire une règle que les attributs ne connaissent pas

Un attribut regarde **une** case. Certaines règles en regardent deux : « une personne qui anime ne paie pas ».

```rust modifier modules/annuaire/src/domain/membre.rs
             .slug();
+        if self.categorie == "animateur" && self.cotisation.units() > 0 {
+            check.refuse("cotisation", "une personne qui anime ne paie pas");
+        }
```

`refuse` prend le nom du champ, puis la phrase à montrer. L'API, la page et les clients reçoivent cette erreur comme les autres.

Autre besoin : `Aya@Exemple.fr` et `aya@exemple.fr` désignent la même personne, mais ce ne sont pas les mêmes lettres. On choisit une seule écriture au moment où la demande arrive :

```rust modifier modules/annuaire/src/adapters/http/membre.rs
-            courriel: request.courriel,
+            courriel: request.courriel.trim().to_lowercase(),
```

| Où écrire quoi | Exemple |
|---|---|
| Un attribut | Une limite sur une seule case |
| `domain` | Une règle entre plusieurs cases |
| `adapters/http` | Nettoyer ce qui arrive |
| La base | Ce qui doit rester vrai même à la même seconde |

```bash execute
cargo fmt --all
```

```bash serveur
FW_DATA_DIR=../types fw serve
```

```bash requete
curl -s -w ' %{http_code}\n' -b ../types.txt http://127.0.0.1:3000/api/v1/annuaire/membres -H 'Content-Type: application/json' -d '{
  "nom":"Koffi", "pseudo":"koffi", "courriel":" Koffi@Exemple.fr ",
  "categorie":"animateur", "parts":1, "cotisation":"12.50",
  "arrivee":"2027-01-05T09:00:00Z", "actif":true, "quartier_id":1}'
curl -s -w ' %{http_code}\n' -b ../types.txt http://127.0.0.1:3000/api/v1/annuaire/membres -H 'Content-Type: application/json' -d '{
  "nom":"Koffi", "pseudo":"koffi", "courriel":" Koffi@Exemple.fr ",
  "categorie":"animateur", "parts":1, "cotisation":"0",
  "arrivee":"2027-01-05T09:00:00Z", "actif":true, "quartier_id":1}'
```

```text attendu
"cotisation":"une personne qui anime ne paie pas"
422
"courriel":"koffi@exemple.fr"
201
```

## Et pour ce qui n'a pas de type ?

| Je veux | Je prends | J'ajoute |
|---|---|---|
| Un mot de passe | Rien : employez [les comptes](/notions/comptes/) | Il ne se range jamais tel quel |
| Un pourcentage | `int,min=0,max=100` | |
| Une durée | `int,min=1`, en minutes | L'unité, avec `--hint` |
| Un code postal | `text,min=5,max=5` | Une règle : seulement des chiffres |
| Plusieurs étiquettes | `etiquettes:Etiquette,many` | Voir [les relations](/notions/relations/) |
| Une liste qui grandit | Une autre entité et un lien | |
| Un âge, un total | Aucun champ | Une fonction Rust : il se calcule |

L'âge est un bon piège. Rangé dans la base, il devient faux au premier anniversaire. Rangez la naissance, calculez l'âge.

## Un nom, toutes ses formes

Vous écrivez un nom une fois. `fw` en tire toutes les écritures dont le projet a besoin :

| Où | Pour `LigneCommande` |
|---|---|
| La commande, une structure Rust | `LigneCommande` |
| Un fichier, une variable | `ligne_commande` |
| Les adresses | `ligne_commandes` |
| La table du module `ventes` | `ventes_ligne_commandes` |
| Un lien vers elle | `ligne_commande_id` |
| À l'écran | Ce que dit `--label` |

Le pluriel est fait en ajoutant un `s`. Le français a d'autres idées : `--plural journaux` corrige `Journal`.

| Nom refusé | Pourquoi |
|---|---|
| `livre` pour une ressource | Il faut une majuscule : `Livre` |
| `Prêt` | Un accent. Écrivez `Pret`, et `--label Pret=Prêt` |
| `id` pour un champ | Il est déjà créé |
| `type`, `match`, `fn` | Ce sont des mots de Rust |

## L'erreur classique : le type trop large

« Je mets `text` partout, je verrai plus tard. » Plus tard, la base contient `12 €`, `12,00`, `douze` et `gratuit`. Aucune somme n'est possible, et personne ne sait corriger dix mille lignes. Un type précis coûte un mot le premier jour.

L'erreur inverse existe aussi : tout rendre obligatoire. La personne qui n'a pas de téléphone écrit `0000000000`, et vos données mentent.

## Exercice : la fiche d'un vélo à louer

Écrivez la commande, sans la lancer. Un vélo a :

1. Un numéro gravé, comme `velo-042`, différent pour chaque vélo.
2. Un état : neuf, bon ou en réparation.
3. Un prix par jour, d'au moins un euro.
4. Un nombre de vitesses, de 1 à 30.
5. Une heure limite de retour, 18 h au départ.
6. Des remarques, si besoin.
7. Une photo.

<details>
<summary>Voir la solution</summary>

```bash
fw generate resource Velo --module location \
  numero:slug,unique \
  etat:choice=neuf/bon/en_reparation,default=bon \
  prix:decimal,min=1 \
  vitesses:int,min=1,max=30 \
  retour:time,default=18:00 \
  "remarques:longtext?" \
  "photo:file?" \
  --label Velo=Vélo --label velos=Vélos \
  --hint "prix=En euros, pour une journée"
```

Le numéro est un `slug` et non un `int` : on ne l'additionne pas, et `velo-042` va directement dans une adresse.

`en_reparation` s'écrit sans espace ni accent, et s'affiche donc « En reparation ». Pour rendre son accent à la personne, donnez la phrase correcte au module, dans `modules/location/traductions/fr.toml` :

```toml
"En reparation" = "En réparation"
```

Le projet doit annoncer sa langue, avec `langues = ["fr"]` en haut de `fw.toml`. Lancez ensuite `fw generate wiring`. La base garde `en_reparation`, seul l'affichage change.

</details>

L'essai est fini, revenons à la bibliothèque :

```bash execute
cargo test --quiet --test annuaire_membres
git add --all
git commit --quiet --message "Essayer un annuaire"
git switch --quiet -
```

## À retenir

1. Un champ : un nom, un type, un `?` s'il est facultatif, puis ses attributs.
2. Le type le plus précis contrôle à votre place.
3. Un attribut agit dans le métier, la base, l'API, les pages et les tests.
4. Une règle entre deux cases s'écrit dans `domain`, avec `refuse`.
5. L'argent est un `decimal`, un numéro que l'on n'additionne pas est un texte.
