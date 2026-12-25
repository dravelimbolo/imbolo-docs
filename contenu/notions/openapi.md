+++
titre = "Manipuler OpenAPI et Swagger"
resume = "Lire la notice, essayer une adresse protégée, ajouter exemples et limites, puis surveiller les changements qui cassent."
minutes = 40
+++

## La notice et son lecteur

> **Dans la vie.** Un meuble arrive avec sa notice. Le papier dit tout, mais il est aride. Une vidéo montre les mêmes étapes, et vous pouvez vous arrêter sur chacune. **OpenAPI** est le papier. **Swagger** est la vidéo.

```schema
De votre code à l'écran
Vos routes Rust : adresse, droit, types
/openapi.json : la notice, pour les programmes
/docs : Swagger la montre, pour les personnes
client : les types TypeScript en sont tirés
```

La leçon sur [l'API](/notions/api/) a présenté les deux. Ici, on les prend en main.

## Ce qu'il y a dans la notice

```bash serveur
fw serve
```

```bash requete
curl -s http://127.0.0.1:3000/openapi.json | python3 -c '
import json, sys
notice = json.load(sys.stdin)
print("format", notice["openapi"])
print("titre", notice["info"]["title"])
print("base", notice["servers"][0]["url"])
print("carte", list(notice["paths"]["/catalogue/auteurs/{id}/carte"]))
print("type", notice["components"]["schemas"]["CarteResponse"]["properties"])
print("session", notice["components"]["securitySchemes"]["session"]["in"])
'
```

```text attendu
format 3.1.0
titre bibliotheque
base /api/v1
carte ['get']
type {'initiales': {'type': 'string'}}
session cookie
```

| Partie | Contient | Vient de |
|---|---|---|
| `info` | Le nom et la version de l'application | `Cargo.toml` |
| `servers` | Le début commun des adresses, avec la version | Imbolo |
| `tags` | Un groupe par module | Le préfixe du module et `.about(…)` |
| `paths` | Chaque adresse et ses méthodes | `.get(…)`, `.post(…)` |
| `components.schemas` | Les types envoyés et reçus | Vos structures avec `ToSchema` |
| `components.securitySchemes` | Comment prouver qui l'on est | Imbolo |

## Essayer une adresse protégée

Ouvrez `http://127.0.0.1:3000/docs`. Un cadenas marque les adresses qui demandent une session. Voici comment les ouvrir :

1. Dépliez le groupe `auth`, puis `POST /auth/connexion`.
2. Cliquez sur « Try it out », écrivez votre adresse et votre mot de passe, puis « Execute ».
3. Réponse 200 : le navigateur a gardé le cookie.
4. Dépliez `GET /catalogue/auteurs/{id}/carte`, « Try it out », écrivez `1`, « Execute ».

Vous recevez « code de double authentification requis » ? Vous avez activé le second facteur dans la leçon [Connexion sûre](/notions/connexion-sure/). Ajoutez `"code": "…"` à côté du mot de passe, avec le code du téléphone ou un code de secours.

Le bouton « Authorize » ne sert pas ici. Il attend la valeur du cookie, et une page n'a pas le droit de l'écrire elle-même. C'est voulu : aucun script ne touche à votre session.

| Vous voyez | Cela veut dire |
|---|---|
| 401 | Refaites l'étape 2 |
| 403 | Votre compte n'a pas le droit ou le rôle écrit dans « Accès » |
| 422 | Une valeur est refusée. `fields` dit laquelle |

Attention : « Execute » agit pour de vrai. `DELETE` efface vraiment la fiche.

## Bien décrire une adresse

La carte des auteurs n'a qu'un titre. Que faut-il de plus à quelqu'un qui ne connaît pas la bibliothèque ? Un exemple, une limite, et la raison d'un refus.

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
         .summary("Auteur : carte à imprimer")
+        .description("Initiales en majuscules. **409** si la date de naissance manque.")
```

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
 #[derive(Serialize, ToSchema)]
 struct CarteResponse {
+    /// Une lettre par mot du nom.
+    #[schema(examples("AM"), min_length = 1)]
     initiales: String,
 }
```

```bash serveur
fw serve
```

```bash requete
curl -s http://127.0.0.1:3000/openapi.json | python3 -c '
import json, sys
notice = json.load(sys.stdin)
champ = notice["components"]["schemas"]["CarteResponse"]["properties"]["initiales"]
print(champ["description"], champ["examples"], champ["minLength"])
print(notice["paths"]["/catalogue/auteurs/{id}/carte"]["get"]["description"])
'
```

```text attendu
Une lettre par mot du nom. ['AM'] 1
**409** si la date de naissance manque.
Accès : droit catalogue.auteurs.voir
```

Vous n'avez pas écrit la dernière ligne. Imbolo la tire de la règle d'accès : elle ne peut pas mentir.

| Dans une structure | Effet dans la notice |
|---|---|
| `/// Une phrase` | La description du champ |
| `#[schema(examples("AM"))]` | La valeur déjà remplie dans « Try it out » |
| `#[schema(minimum = 1, maximum = 100)]` | Les bornes d'un nombre |
| `#[schema(min_length = 1, max_length = 255)]` | La longueur d'un texte |
| `#[schema(format = "email")]` | Une précision sur un texte |
| `Option<String>` | `null` est possible |
| Une énumération Rust | La liste des valeurs permises |

`#[schema(…)]` **décrit**, il ne **vérifie** pas. Écrire `minimum = 1` n'empêche personne d'envoyer `0`. La règle reste dans `domain`.

> **Dans la vie.** Le panneau « hauteur maximale 2 mètres » ne mesure pas les camions. Il faut aussi une barrière.

## Décrire une adresse écrite à la main

| Votre fonction | Ce que vous écrivez après la route |
|---|---|
| Rend un élément | `.returns::<CarteResponse>(StatusCode::OK)` |
| Rend une liste | `.returns_list::<LivreResponse>(StatusCode::OK)` |
| Rend une liste avec `Total` | La même chose, puis `.counted()` |
| Reçoit `Input<LivreRequest>` | `.accepts::<LivreRequest>()` |
| Lit `Query<LivreQuery>` | `.parameters::<LivreQuery>()` |
| Ne rend rien | `.answers(StatusCode::NO_CONTENT)` |

Chaque mot s'applique à la route **juste au-dessus**. Un `.summary` placé trop bas décrit la mauvaise adresse, et rien ne vous prévient. Relisez `/docs` après chaque ajout.

Les réponses 401, 403, 404 et 422 s'ajoutent toutes seules, d'après la règle d'accès et les paramètres.

## Donner la notice à un autre outil

```bash execute
fw openapi --output ../avant.json
```

| Outil | Ce qu'il en fait |
|---|---|
| Postman, Bruno, Insomnia | Importe toutes les adresses, prêtes à essayer |
| `fw generate client` | Écrit `client/openapi.json`, d'où sortent les types TypeScript |
| Un générateur pour Python, Kotlin ou Swift | Fabrique un client dans ce langage |

En ligne, `/docs` et `/openapi.json` sont fermés. Donnez le fichier à votre partenaire, ou ouvrez-les avec `FW_DOCUMENTATION=1`.

## Voir un changement qui casse

Un fichier se compare. Renommons un champ, sans réfléchir :

```bash execute
sed -i 's/^    initiales: String,/    #[serde(rename = "lettres")]\n    initiales: String,/' modules/catalogue/src/adapters/http/auteur.rs
fw openapi --output ../apres.json
```

```python fichier ../casse.py
"""Champs que les anciens clients lisent encore et qui ont disparu."""

import json
from pathlib import Path


def champs(fichier):
    notice = json.loads(Path(fichier).read_text())
    types = notice["components"]["schemas"].items()
    return {f"{nom}.{champ}" for nom, type_ in types for champ in type_.get("properties", {})}


avant, apres = champs("../avant.json"), champs("../apres.json")
print("disparus :", sorted(avant - apres))
print("nouveaux :", sorted(apres - avant))
```

```bash execute
python3 ../casse.py
```

```text attendu
disparus : ['CarteResponse.initiales']
nouveaux : ['CarteResponse.lettres']
```

Un nouveau champ ne gêne personne. Un champ disparu casse un client : c'est interdit dans `v1`. Annulons :

```bash execute
sed -i '/#\[serde(rename = "lettres")\]/d' modules/catalogue/src/adapters/http/auteur.rs
fw openapi --output ../apres.json
python3 ../casse.py
```

```text attendu
disparus : []
nouveaux : []
```

Ce petit programme ne regarde que les noms. Un type changé, `40` devenu `"40"`, casse aussi. Relisez toujours la différence en entier avant de livrer.

## L'erreur classique : une notice écrite à côté

Dans beaucoup de projets, la documentation est un fichier tenu à la main. Au troisième changement pressé, elle ment. Ici, la notice **est** le code : une route sans description apparaît quand même, avec son droit et ses types.

## Exercice : un nombre de pages

Dans `LivreRequest`, le champ `pages` n'a ni explication ni exemple. Que voulez-vous qu'un inconnu lise ? Écrivez les deux lignes.

<details>
<summary>Voir la solution</summary>

```rust
/// Nombre de pages imprimées, couverture non comprise.
#[schema(examples(320), minimum = 1)]
pages: i64,
```

La phrase répond à une vraie question : faut-il compter la couverture ? « Nombre de pages » n'aurait rien appris à personne. `minimum = 1` annonce la règle déjà écrite dans `domain`.

</details>

```bash execute
cargo fmt --all
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Décrire la carte des auteurs"
```

## À retenir

1. OpenAPI est la notice, Swagger la montre.
2. Dans Swagger, on se connecte avec `POST /auth/connexion`, pas avec « Authorize ».
3. `#[schema(…)]` décrit, `domain` vérifie.
4. Avant de livrer, on compare les deux notices : rien ne doit disparaître.
