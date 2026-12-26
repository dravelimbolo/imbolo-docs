+++
titre = "Langues, dates et fuseaux"
resume = "Parler à chaque personne dans sa langue, et lui donner la bonne heure où qu'elle soit."
minutes = 40
+++

## La même chose, dite autrement

> **Dans la vie.** Dans une gare internationale, le départ est unique. L'annonce est faite en trois langues, et l'heure affichée est celle de la ville.

Une langue change les **mots**. Un fuseau change la **façon de dire l'heure**. Aucun des deux ne change ce qui est enregistré.

## Déclarer

```toml modifier fw.toml
 schema = 1
+langues = ["fr", "en"]
```

```toml modifier fw.toml
 theme = "riviere"
+fuseau = "Europe/Paris"
```

```bash execute
fw generate wiring
```

La première langue sert quand rien d'autre n'est connu. Sans `fuseau`, les pages montrent l'heure UTC, celle qui sert de référence à toute la planète.

## Qui choisit ?

```schema
La langue, dans l'ordre
Le compte : la personne l'a choisie dans ses préférences
Le navigateur : il annonce les langues qu'elle lit
Le projet : la première de la liste
```

Le fuseau suit le compte, puis le projet. Chaque personne règle les deux dans « Mon compte ».

## Traduire une page

La phrase française est la clé. On la garde lisible dans le gabarit :

```html modifier interface/templates/vitrine.html
-{% block titre %}Vitrine{% endblock %}
+{% block titre %}{{ frame.t("Vitrine") }}{% endblock %}
```

```toml fichier traductions/en.toml
"Vitrine" = "Showcase"
```

| Dans un gabarit | Résultat |
|---|---|
| `{{ frame.t("Vitrine") }}` | La phrase traduite |
| `{{ frame.t("Étage " ~ numero) }}` | Clé `Étage {numero}`, la valeur se place où il faut |
| `{{ frame.count(n, "livre", "livres") }}` | Le mot accordé, puis traduit |
| `{{ frame.shown(seance.debut) }}` | Une date écrite comme dans le pays |

Le texte d'un module se traduit dans le module. Il le suivra s'il change de projet :

```toml fichier modules/agenda/traductions/en.toml
"Séance" = "Session"
"Séances" = "Sessions"
"Titre" = "Title"
"Début" = "Start"
"Salle" = "Room"
"Complet" = "Full"
"Affiche" = "Poster"
```

```bash execute
fw generate wiring
```

```bash serveur
fw serve
```

```bash requete
P=http://127.0.0.1:3000/agenda/pages/seances
curl -s -b ../moi.txt -H 'Accept-Language: en' $P | grep '<h1>'
curl -s -b ../moi.txt -H 'Accept-Language: fr' $P | grep '<h1>'
```

```text attendu
<h1>Sessions</h1>
<h1>Séances</h1>
```

Les erreurs aussi changent de langue. Votre code Rust garde le français : `"un livre a au moins une page"` est déjà une clé.

Ne traduisez jamais une **donnée**. Le titre d'un livre reste le titre d'un livre.

## Trouver les oublis

```bash execute
fw check --only traductions > ../oublis.txt 2>&1 || true
head -3 ../oublis.txt
```

```text attendu
n'est pas traduit
```

Chaque ligne donne le fichier, son numéro et la phrase. Le reste de la bibliothèque n'est pas encore traduit : c'est normal, et rien n'est cassé. Une phrase sans traduction s'affiche en français.

## Deux sortes de temps

| Type | Répond à | Exemple | Fuseau ? |
|---|---|---|---|
| `date` | Quel jour ? | Une naissance | Non |
| `datetime` | À quel instant ? | Le début d'une séance | Oui |

> **Dans la vie.** Une personne née le 8 mars est née le 8 mars, même si elle déménage au Japon. Mais quand Paris et Tokyo s'appellent « à 18 heures », il faut préciser les 18 heures de qui.

Un `datetime` est toujours **enregistré en UTC**. On le traduit à l'affichage. La séance créée tout à l'heure commence à `18:00:00Z`, où `Z` veut dire UTC. Sa fiche l'affiche dans le fuseau de la personne :

```bash requete
P=http://127.0.0.1:3000/agenda/pages/seances/1/fiche
curl -s -b ../moi.txt $P | grep -o '05/02/2027 [0-9:]*'
curl -s -b ../moi.txt -b 'fuseau=Asia/Tokyo' $P | grep -o '0[56]/02/2027 [0-9:]*'
```

```text attendu
05/02/2027 19:00
06/02/2027 03:00
```

C'est le même instant. À Tokyo, on est déjà le lendemain.

L'API accepte un décalage, comme `2027-02-05T19:00:00+01:00`, et répond toujours en UTC. Une heure sans décalage est refusée : on ne saurait pas de quelle ville elle vient.

## Calculer avec le temps

`imbolo_runtime::time` donne `Date`, `Instant` et la bibliothèque `jiff` :

```rust
use imbolo_runtime::time::jiff::ToSpan;

let retour = emprunt.get().checked_add(3.weeks());
```

`checked_add` rend un `Result` : une date peut sortir du calendrier.

N'ajoutez pas « 86 400 secondes » pour dire « demain ». Deux jours par an durent 23 ou 25 heures, au changement d'heure. `1.day()` le sait.

Ces nuits-là, une heure n'existe pas et une autre existe deux fois. Dans un formulaire, Imbolo refuse cette heure et l'explique, au lieu de deviner.

`Zone::named("Europe/Paris")` donne un fuseau, et `zone.local(instant)` l'heure de là-bas. Dans une page, `frame.shown` le fait pour vous.

## Ajouter une langue

`fw` fournit ses propres messages en français et en anglais. Pour le lingala, ajoutez `"ln"` à la liste et créez `traductions/ln.toml`. Il faudra y traduire aussi les messages d'Imbolo, comme « est obligatoire ».

## L'erreur classique : coller des morceaux

`"Il reste " + n + " places"` ne se traduit pas : l'ordre des mots change d'une langue à l'autre. Écrivez une phrase entière avec un trou nommé :

```toml
"il reste {nombre} places" = "{nombre} seats left"
```

## Exercice : quel type ?

`date` ou `datetime` ?

1. Le jour de retour d'un livre.
2. Le début d'une visioconférence.
3. L'anniversaire d'un lecteur.
4. Le moment où une facture a été payée.

<details>
<summary>Voir la solution</summary>

1. `date`. Le livre revient « le 12 », peu importe l'heure.
2. `datetime`. Les participants sont peut-être dans plusieurs pays.
3. `date`. Avec un `datetime`, il fêterait parfois son anniversaire la veille.
4. `datetime`. En cas de litige, on veut l'instant exact.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Parler anglais et afficher la bonne heure"
```

## À retenir

1. La phrase française est la clé, entière, avec des trous nommés.
2. On enregistre en UTC, on affiche dans le fuseau de la personne.
3. `date` pour un jour, `datetime` pour un instant.
4. Une donnée ne se traduit pas.
