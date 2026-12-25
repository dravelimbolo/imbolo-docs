+++
titre = "L'API, sa version et Swagger"
resume = "Parler à votre application depuis un autre programme, la documenter sans effort et la faire évoluer sans casser personne."
minutes = 40
+++

## Un guichet pour les programmes

Une page est faite pour des yeux. Une **API** est faite pour un programme : une application de téléphone, un site partenaire, une borne dans le hall.

> **Dans la vie.** Un distributeur de billets et un guichetier donnent accès au même compte. L'un parle avec des boutons, l'autre avec des phrases. Derrière, c'est la même banque et les mêmes règles.

Dans Imbolo aussi : la page et l'API appellent le même service. Une règle écrite une fois vaut pour les deux.

## Une demande, une réponse

```schema
Les quatre morceaux d'une demande
La méthode : ce que je veux faire
L'adresse : sur quoi
Les en-têtes : qui je suis, dans quel format j'écris
Le corps : ce que j'envoie, en JSON
```

| Méthode | Sens | Exemple | Réussite |
|---|---|---|---|
| `GET` | Lire, sans rien changer | `GET /livres/1` | 200 |
| `POST` | Ajouter | `POST /livres` | 201 |
| `PUT` | Remplacer en entier | `PUT /livres/1` | 200 |
| `PATCH` | Changer une partie | `PATCH /livres/1` | 200 |
| `DELETE` | Supprimer | `DELETE /livres/1` | 204 |

`fw generate resource` écrit toutes ces adresses, sauf `PATCH`. Avec `PUT`, un champ facultatif oublié est donc **vidé** : renvoyez la fiche entière.

Le **JSON** est la façon d'écrire les données : des noms entre guillemets, deux points, une valeur.

```bash serveur
fw serve
```

```bash requete
curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres/2
```

```text attendu
"titre":"Court","pages":40,"disponible":true
```

## Swagger, la notice qui s'écrit seule

Ouvrez `http://127.0.0.1:3000/docs`. Toutes les adresses de votre application y sont, rangées par module. Le bouton « Try it out » permet de les essayer. Connectez-vous d'abord dans un autre onglet : Swagger emploie la même session.

| Adresse | Pour qui |
|---|---|
| `/docs` | Une personne |
| `/openapi.json` | Un programme |

**OpenAPI** est le format de la notice. **Swagger** est l'écran qui la montre. Beaucoup d'outils lisent OpenAPI : ils fabriquent un client dans presque tous les langages.

La notice vient de vos routes. Une adresse ne peut donc pas manquer. À vous d'y ajouter des phrases :

| Écrit après la route | Ce que l'on voit |
|---|---|
| `.about("…")` | Une phrase à côté du nom du module |
| `.summary("…")` | Le titre court de l'adresse |
| `.description("…")` | L'explication, en Markdown |
| `.parameters::<T>()` | Ce qui suit `?` |
| `.accepts::<T>()` | Ce que l'on envoie |
| `.returns::<T>(…)`, `.returns_list::<T>(…)` | Ce que l'on reçoit, un élément ou une liste |
| `.counted()` | La réponse annonce un total |
| `.answers(…)` | Une réponse sans contenu |
| Un commentaire `///` sur un champ | La description de ce champ |

Complétons notre adresse des livres les plus longs :

```rust modifier modules/catalogue/src/adapters/http/livre.rs
         .summary("Livres disponibles les plus longs")
+        .description("Trois livres au plus, du plus long au plus court. **Un livre emprunté n'y est pas.**")
```

```rust modifier modules/catalogue/src/adapters/http/livre.rs
     pages: i64,
     disponible: bool,
     /// Identifiant de Auteur.
     auteur_id: i64,
     /// Nom de l'élément lié, en lecture seule.
     auteur: Option<String>,
+    /// Langue du texte, `null` si personne ne l'a renseignée.
     langue: Option<String>,
```

On peut écrire la notice dans un fichier, sans lancer l'application :

```bash execute
fw openapi --output ../bibliotheque.json
grep -o "Un livre emprunté n'y est pas" ../bibliotheque.json
grep -o 'Langue du texte' ../bibliotheque.json | head -1
```

```text attendu
Un livre emprunté n'y est pas
Langue du texte
```

Attention : ces commentaires deviennent publics. « À corriger, ne marche pas le lundi » se lira dans la notice.

En ligne, `/docs` est fermé. `FW_DOCUMENTATION=1` l'ouvre, si vous voulez une notice publique.

## Pourquoi `v1` dans l'adresse ?

Une application installée sur un téléphone ne se met pas à jour en même temps que votre serveur. Elle continue à parler comme au premier jour.

> **Dans la vie.** Une prise électrique a gardé la même forme pendant des dizaines d'années. On peut améliorer la centrale tous les jours, tant que la prise ne change pas.

`v1` est la forme de la prise. Imbolo le place tout seul devant les adresses de l'API.

| Changement | Avec v1 | Pourquoi |
|---|---|---|
| Une adresse de plus | Oui | Personne ne l'employait |
| Un champ de plus dans une réponse | Oui | Un bon client ignore ce qu'il ne connaît pas |
| Un champ facultatif de plus à l'envoi | Oui | L'absence reste acceptée |
| Retirer ou renommer un champ | **Non** | Quelqu'un le lit |
| Changer un type, `40` en `"40"` | **Non** | Le calcul d'un autre se casse |
| Rendre un champ obligatoire | **Non** | Les anciens clients ne l'envoient pas |

Notre champ `langue` respectait ces règles. Aucun ancien client n'a cessé de marcher.

Comment faire un changement interdit ? On ajoute à côté, on prévient, on attend, puis on retire. Par exemple, une nouvelle adresse `/livres-detailles`, pendant que l'ancienne continue. Aujourd'hui, Imbolo sert une seule version, `v1` : une `v2` complète demanderait son propre préfixe dans une version future.

## Les erreurs ont toutes la même forme

```bash serveur
fw serve
```

```bash requete
curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres -H 'Content-Type: application/json' \
  -d '{"titre":"","pages":0,"disponible":true,"auteur_id":1}'
```

```text attendu
"kind":"invalid"
"fields":{"pages":"un livre a au moins une page","titre":"est obligatoire"}
```

| Morceau | Pour |
|---|---|
| `kind` | Le programme, qui décide quoi faire. Il ne change pas |
| `message` | La personne. Il peut être traduit |
| `fields` | L'écran, qui place chaque message sous sa case |

Un client ne doit jamais comparer `message` : il change avec la langue.

## Appeler l'API depuis un programme

La session est un cookie. Un programme fait donc comme le navigateur : il se connecte, garde le cookie, puis le renvoie. En Python, avec les outils fournis :

```python fichier ../client.py
import http.cookiejar
import json
import urllib.request

API = "http://127.0.0.1:3000/api/v1"
cookies = http.cookiejar.CookieJar()
navigateur = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(cookies))


def envoyer(adresse, contenu=None):
    corps = json.dumps(contenu).encode() if contenu else None
    demande = urllib.request.Request(API + adresse, corps, {"Content-Type": "application/json"})
    return json.load(navigateur.open(demande))


envoyer("/auth/connexion", {"email": "moi@example.org", "password": "un-essai-sur-ma-machine"})
for livre in envoyer("/catalogue/livres/plus-longs"):
    print(livre["titre"], livre["pages"])
```

```bash requete
python3 ../client.py
```

```text attendu
Le fleuve 320
Court 40
```

Le mot de passe est écrit dans ce fichier pour l'essai. Un vrai programme le lit dans son environnement, et emploie un compte à lui, avec seulement les droits dont il a besoin.

## L'erreur classique : répondre 200 à une erreur

`200 {"erreur": "livre introuvable"}` trompe tout le monde : le client, le cache, la surveillance. Avec `Result` et `ErrorKind`, le bon code part tout seul. La leçon [Erreurs](/notions/erreurs/) les donne tous.

## Exercice : v1 ou pas ?

Dites si chaque changement peut rester dans la version 1.

1. Ajouter `resume` à la réponse d'un livre.
2. Renommer `pages` en `nombre_de_pages`.
3. Accepter un livre sans auteur à l'envoi.
4. Répondre `null` dans `auteur_id` pour ces livres.

<details>
<summary>Voir la solution</summary>

1. Oui. Un champ de plus ne gêne personne.
2. Non. Ajoutez `nombre_de_pages`, gardez `pages` et annoncez son retrait.
3. Oui, à l'envoi : on accepte plus qu'avant.
4. Non ! C'est le piège du numéro 3. Un ancien client attend toujours un nombre, et reçoit maintenant `null`.

</details>

```bash execute
cargo fmt --all
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Décrire l'API des livres"
```

## À retenir

1. La page et l'API partagent le même service, donc les mêmes règles.
2. La notice vient des routes. Vous ajoutez les phrases.
3. Dans `v1`, on ajoute, on ne retire pas.
4. Un programme lit `kind` et `fields`, jamais `message`.
