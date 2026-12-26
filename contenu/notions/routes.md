+++
titre = "La route"
resume = "Ouvrir une adresse, dire qui peut entrer, et comprendre comment la bonne fonction est choisie."
minutes = 35
+++

## La porte et son gardien

> **Dans la vie.** Chaque porte d'un immeuble a un numéro et une règle : tout le monde, les habitants, le gardien seulement. Une porte sans règle n'est pas « ouverte par défaut » : on ne la pose pas.

Une route réunit une adresse, une règle et une fonction :

```rust
routes.page("/regles", Access::Public, regles)
```

La règle est obligatoire. Il est donc impossible de publier une page en oubliant de dire qui la voit.

```schema
Vous êtes ici : à l'entrée
Le navigateur : envoie une méthode et une adresse
La route : les reconnaît, vérifie le droit, choisit la fonction
Le contrôleur : fait la suite
```

## Son rôle, et pourquoi il compte

| C'est son travail | Ce n'est pas son travail |
|---|---|
| Associer `GET /auteurs/12` à une fonction | Chercher l'auteur 12 |
| Laisser entrer, ou refuser | Vérifier que le nom est rempli |
| Présenter l'action dans `/docs` | Mettre en forme la réponse |

La liste des routes est le plan de votre application. Une personne qui arrive dans le projet la lit en premier : elle y voit tout ce que l'on peut faire, et qui peut le faire. Si chaque fonction vérifiait les droits elle-même, il faudrait les lire toutes pour savoir ce qui est ouvert.

## Comment l'adresse se construit

Dans `adapters/http/auteur.rs`, la route s'écrit `"/{id}"`. Pourtant, on appelle `/api/v1/catalogue/auteurs/1`. D'où vient le début ?

```schema
Chaque étage ajoute son morceau
L'API : /api/v1
Le module : /catalogue
La ressource : /auteurs
La route : /{id}
```

Chaque étage emploie `nest`, « ranger dans ». Une ressource ne connaît donc pas l'adresse complète, et deux modules peuvent avoir chacun leur `/{id}` sans se gêner.

## Comment la bonne route est choisie

```schema
De la demande à la fonction
Comparer : le chemin correspond-il à une route ?
Rien ne correspond : 404
Regarder la méthode : GET, POST ou une autre ?
Mauvaise méthode : 405
Appliquer la règle : 401 ou 403 si elle refuse
Appeler : le contrôleur commence
```

Un morceau écrit en toutes lettres passe avant un morceau variable. `/auteurs/a-completer` arrive donc à `a_completer`, et non à `find` avec le numéro « a-completer ». L'ordre des lignes dans le fichier ne change rien.

## Les quatre règles

| Règle | Qui entre | Sinon |
|---|---|---|
| `Access::Public` | Tout le monde | |
| `Access::Authenticated` | Les personnes connectées | 401, ou la page de connexion dans un navigateur |
| `Access::Role("admin")` | Celles qui ont ce rôle | 403 |
| `Access::Permission("catalogue.auteurs.voir")` | Celles qui ont ce droit, donné à elles ou à leur groupe | 403 |

`fw generate resource` emploie la dernière. En haut de `adapters/http/auteur.rs`, quatre noms évitent de la recopier :

```rust
pub(super) const READ: Access = Access::Permission("catalogue.auteurs.voir");
pub(super) const CREATE: Access = Access::Permission("catalogue.auteurs.ajouter");
pub(super) const UPDATE: Access = Access::Permission("catalogue.auteurs.modifier");
pub(super) const DELETE: Access = Access::Permission("catalogue.auteurs.supprimer");
```

L'administrateur a tous les droits. Il donne les autres depuis les écrans des comptes et des groupes : la leçon sur [les comptes](/notions/comptes/) le montre.

## Trois pages, trois règles

Une page a besoin d'un **gabarit**, un fichier HTML avec des trous. La [leçon sur les gabarits](/notions/gabarits/) les détaille. Écrivons-en un seul, employé pour chaque salle :

```html fichier interface/templates/salle.html
{% extends "gabarits/page.html" %}

{% block titre %}{{ nom }}{% endblock %}

{% block contenu %}
<h1>{{ nom }}</h1>
<p>{{ texte }}</p>
{% endblock %}
```

```rust fichier interface/src/salles.rs
//! Les salles de la bibliothèque, une règle d'accès par salle.

use askama::Template;
use imbolo_runtime::access::{Access, Identity, Routes};
use imbolo_runtime::input::Path;
use imbolo_runtime::page::{Frame, Page};
use imbolo_runtime::{Error, ErrorKind, Result};

#[derive(Template)]
#[template(path = "salle.html")]
struct SallePage {
    frame: Frame,
    nom: String,
    texte: String,
}

/// Ajoute les pages des salles.
pub fn attach(routes: Routes) -> Routes {
    routes
        .page("/hall", Access::Public, hall)
        .page("/lecture", Access::Authenticated, lecture)
        .page("/reserve", Access::Role("admin"), reserve)
        .page("/etages/{numero}", Access::Public, etage)
}

fn salle(frame: Frame, nom: &str, texte: String) -> Page<SallePage> {
    let nom = nom.to_owned();
    Page(SallePage { frame, nom, texte })
}

async fn hall(frame: Frame) -> Page<SallePage> {
    salle(frame, "Hall", "Bienvenue à tous.".to_owned())
}

async fn lecture(frame: Frame, lecteur: Identity) -> Page<SallePage> {
    let texte = format!("Votre carte porte le numéro {}.", lecteur.id);
    salle(frame, "Salle de lecture", texte)
}

async fn reserve(frame: Frame) -> Page<SallePage> {
    salle(frame, "Réserve", "Les livres rares sont ici.".to_owned())
}

async fn etage(frame: Frame, Path(numero): Path<u8>) -> Result<Page<SallePage>> {
    if numero > 3 {
        return Err(Error::new(ErrorKind::NotFound, "cet étage n'existe pas"));
    }
    Ok(salle(frame, "Étage", format!("Vous êtes au niveau {numero}.")))
}
```

```rust modifier interface/src/lib.rs
 pub mod project;
+mod salles;
 mod theme;
```

```rust modifier interface/src/lib.rs
     let routes = bienvenue::attach(routes);
+    let routes = salles::attach(routes);
```

### Lire ce code

| Morceau | Ce qu'il fait |
|---|---|
| `struct SallePage` | La liste des valeurs que le gabarit pourra afficher |
| `#[template(path = "salle.html")]` | Relie cette structure à son fichier HTML |
| `pub fn attach(routes: Routes)` | Reçoit les routes existantes, ajoute les nôtres, rend le tout |
| `async fn hall(…)` | La fonction appelée quand quelqu'un ouvre `/hall`. `async` lui permet d'attendre sans bloquer les autres visiteurs |
| `lecteur: Identity` | « Donnez-moi la personne connectée » |
| `Path(numero): Path<u8>` | « Prenez ce qui est écrit à la place de `{numero}`, et vérifiez que c'est un petit nombre » |
| `Result<…>` | Cette fonction peut réussir ou refuser |
| `Err(Error::new(…))` | Le refus : l'étage 9 n'existe pas |

`hall` ne peut pas échouer, elle rend donc une `Page`. `etage` peut refuser, elle rend un `Result`. Le type annonce déjà ce qui peut arriver.

Les deux dernières modifications branchent le fichier : `mod salles;` dit à Rust qu'il existe, `salles::attach(routes)` ajoute ses pages. Oublier la seconde donne une page introuvable, sans erreur de compilation.

### Ce qui se passe quand on ouvre /lecture

```schema
Une personne demande /lecture
L'adresse : existe-t-elle ? Sinon, 404
La règle : Authenticated. Y a-t-il une session ? Sinon, 401
La fonction : lecture reçoit la personne et prépare le texte
Le gabarit : salle.html reçoit le titre et le texte
```

Votre fonction n'est appelée **que** si la règle est respectée. Elle n'a donc rien à vérifier elle-même.

Lancez l'application :

```bash serveur
fw serve
```

```bash requete
curl -s -o /dev/null -w 'hall %{http_code}\n' http://127.0.0.1:3000/hall
curl -s -o /dev/null -w 'lecture %{http_code}\n' http://127.0.0.1:3000/lecture
curl -s http://127.0.0.1:3000/etages/2 | grep niveau
```

```text attendu
hall 200
lecture 401
Vous êtes au niveau 2.
```

<!-- verifier
test "$(curl -s -o /dev/null -w '%{http_code}' -b ../moi.txt -X PATCH http://127.0.0.1:3000/api/v1/catalogue/auteurs/1)" = 405
curl -sf -c ../moi.txt http://127.0.0.1:3000/api/v1/auth/connexion -H 'Content-Type: application/json' -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
curl -sf -b ../moi.txt http://127.0.0.1:3000/lecture | grep 'Votre carte porte le numéro 1'
curl -sf -b ../moi.txt http://127.0.0.1:3000/reserve | grep 'livres rares'
test "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:3000/etages/9)" = 404
-->

Dans le navigateur, ouvrez `/lecture` : vous arrivez sur la page de connexion, puis vous revenez à la salle demandée.

## Ce qu'une fonction peut demander

Vous écrivez ce dont vous avez besoin entre les parenthèses. Imbolo le fournit.

| Paramètre | Ce qu'il donne |
|---|---|
| `Frame` | Le cadre de la page : personne, langue, page ouverte |
| `Identity` | La personne connectée : `id`, `roles`, `has_role("admin")` |
| `Path(numero): Path<u8>` | Un morceau de l'adresse, `/etages/{numero}` |
| `Query(filtre): Query<Filtre>` | Ce qui suit `?` dans l'adresse |
| `Criteria { state, content }: Criteria<Filtre>` | La même chose pour une liste, avec les erreurs de chaque critère |
| `Input(contenu): Input<Livre>` | Le corps envoyé à l'API |
| `Form { state, content }: Form<Livre>` | Un formulaire de page, avec ses erreurs |
| `State(service): State<Arc<Service>>` | Le service donné par `with_state` |

`Identity` vient de la session, jamais de la demande. Personne ne peut se faire passer pour un autre en changeant une valeur.

## Toutes les sortes de routes

| Méthode | Pour | Adresse |
|---|---|---|
| `page` | Montrer une page | Telle quelle |
| `action` | Recevoir le formulaire d'une page | Telle quelle |
| `asset` | Servir une image ou un style contenu dans le programme | Telle quelle |
| `socket` | Garder une connexion ouverte | Telle quelle |
| `get`, `post`, `put`, `patch`, `delete` | L'API | Précédée de `/api/v1` |
| `nest("/livres", …)` | Ranger un groupe sous un même début | |
| `merge(…)` | Réunir deux groupes | |

Pour l'API, d'autres mots servent à la présenter dans `/docs` : `summary`, `description`, `about`, `parameters`, `accepts`, `returns`, `returns_list`, `counted`, `answers`.

## L'erreur classique : cacher au lieu de fermer

Retirer le lien « Réserve » du menu ne ferme rien : l'adresse existe encore. Le lien caché est une politesse, la règle de la route est la serrure. Dans un gabarit, `frame.has_role("admin")` gère la politesse.

## Exercice : la salle des archives

Ajoutez `/archives/{annee}`, réservée aux personnes connectées. Une année avant 1900 donne une page introuvable.

<details>
<summary>Voir la solution</summary>

```rust modifier interface/src/salles.rs
         .page("/etages/{numero}", Access::Public, etage)
+        .page("/archives/{annee}", Access::Authenticated, archives)
 }
```

```rust modifier interface/src/salles.rs
+async fn archives(frame: Frame, Path(annee): Path<u16>) -> Result<Page<SallePage>> {
+    if annee < 1900 {
+        return Err(Error::new(ErrorKind::NotFound, "aucune archive si ancienne"));
+    }
+    Ok(salle(frame, "Archives", format!("Année {annee}.")))
+}
+
 async fn etage(frame: Frame, Path(numero): Path<u8>) -> Result<Page<SallePage>> {
```

`Path<u16>` refuse déjà `/archives/hier` : ce n'est pas un nombre. Vous n'avez rien à écrire pour cela.

</details>

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/archives/1950 | grep 'Année 1950'
test "$(curl -s -o /dev/null -w '%{http_code}' -b ../moi.txt http://127.0.0.1:3000/archives/1800)" = 404
test "$(curl -s -o /dev/null -w '%{http_code}' -b ../moi.txt http://127.0.0.1:3000/archives/hier)" != 200
-->

```bash execute
cargo fmt --all
git add --all
git commit --quiet --message "Ajouter les salles"
```

## À retenir

1. Une adresse, une règle, une fonction. La règle n'est jamais facultative.
2. `Public`, `Authenticated`, `Role`, `Permission` : il n'y a que quatre règles.
3. L'adresse complète s'assemble étage par étage, avec `nest`.
4. Une fonction demande ce qu'il lui faut, Imbolo le fournit et le vérifie.
