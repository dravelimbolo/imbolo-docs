+++
titre = "Les formulaires"
resume = "Poser des questions, lire les réponses, montrer chaque erreur au bon endroit, sans perdre ce que la personne a écrit."
minutes = 40
+++

## Un guichet bien tenu

> **Dans la vie.** Vous rendez un formulaire à la mairie. Mauvais guichet : « C'est faux, recommencez. » Bon guichet : « Il manque la date, ici. Le reste est bon. » Et l'on vous rend **votre** feuille, pas une feuille vide.

Un bon formulaire web se comporte comme le bon guichet.

```schema
La vie d'un formulaire
Afficher : la page montre des champs vides
Envoyer : le navigateur envoie les réponses
Lire : Imbolo transforme les textes en valeurs Rust
Vérifier : vos règles disent ce qui ne va pas
Répondre : la même feuille avec les erreurs, ou une page de confirmation
```

## Quelles pièces y participent ?

Un formulaire n'est pas une pièce de plus. C'est un travail d'équipe entre celles que vous connaissez :

```schema
Qui fait quoi dans un formulaire
Le gabarit : dessine les champs et montre les erreurs
La route : une adresse, deux portes, GET et POST
Le contrôleur : lit les réponses et choisit la suite
Le modèle : dit ce qui est correct
Le service : décide et enregistre
```

| Demande | Route | Contrôleur | Résultat |
|---|---|---|---|
| `GET /proposition` | `.page(…)` | `afficher` | Une feuille vide |
| `POST /proposition` | `.action(…)` | `recevoir` | La feuille avec ses erreurs, ou un reçu |

Pourquoi ce soin ? Un formulaire est l'endroit où vos données naissent. Une faute acceptée ici se retrouve dans la base, puis dans chaque page qui la lit.

Nous allons permettre aux lecteurs de proposer un livre à acheter. Cette page se suffit à elle-même : tout tient dans un fichier. Nous verrons ensuite un formulaire relié à un service et à une table.

## Décrire ce que l'on attend

Tout commence par une structure. Elle est la liste des questions, avec le type de chaque réponse :

```rust fichier interface/src/proposition.rs
//! Proposer un livre à la bibliothèque.

use askama::Template;
use axum::response::{IntoResponse, Response};
use imbolo_runtime::access::{Access, Routes};
use imbolo_runtime::input::{Choice, Form, FormState};
use imbolo_runtime::page::{Frame, Page, again, done};
use imbolo_runtime::{Error, Result};
use serde::Deserialize;

const ADRESSE: &str = "/proposition";
const RAYONS: [(i64, &str); 3] = [(1, "Romans"), (2, "Sciences"), (3, "Jeunesse")];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposition {
    titre: String,
    courriel: String,
    pages: Option<i64>,
    rayon: i64,
    urgent: bool,
}

impl Proposition {
    /// Rend chaque réponse incorrecte avec son explication.
    fn errors(&self) -> Vec<(&'static str, &'static str)> {
        let mut errors = Vec::new();
        if self.titre.trim().chars().count() < 2 {
            errors.push(("titre", "écrivez au moins deux lettres"));
        }
        if !self.courriel.contains('@') {
            errors.push(("courriel", "il manque le signe @"));
        }
        if self.pages.is_some_and(|pages| pages < 1) {
            errors.push(("pages", "un livre a au moins une page"));
        }
        if RAYONS.iter().all(|(id, _)| *id != self.rayon) {
            errors.push(("rayon", "rayon inconnu"));
        }
        errors
    }
}

#[derive(Template)]
#[template(path = "proposition.html")]
struct PropositionPage {
    frame: Frame,
    form: FormState,
    rayons: Vec<Choice>,
}

impl PropositionPage {
    fn new(frame: Frame, form: FormState) -> Self {
        let rayons = RAYONS.map(|(id, nom)| Choice {
            id,
            label: nom.to_owned(),
        });
        Self {
            frame,
            form,
            rayons: rayons.into(),
        }
    }
}

/// Ajoute la page et la réception du formulaire.
pub fn attach(routes: Routes) -> Routes {
    routes
        .page(ADRESSE, Access::Public, afficher)
        .action(ADRESSE, Access::Public, recevoir)
}

async fn afficher(frame: Frame) -> Page<PropositionPage> {
    Page(PropositionPage::new(frame, FormState::default()))
}

async fn recevoir(
    frame: Frame,
    Form { state, content }: Form<Proposition>,
) -> Result<Response> {
    match content.and_then(verifier) {
        Ok(proposition) => {
            // Ici, votre service enregistrerait la proposition.
            let avis = if proposition.urgent { "urgente" } else { "recue" };
            Ok(done(ADRESSE, avis)?.into_response())
        }
        Err(error) => again(state, error, |form| PropositionPage::new(frame, form)),
    }
}

fn verifier(proposition: Proposition) -> Result<Proposition> {
    let errors = proposition.errors();
    if errors.is_empty() {
        Ok(proposition)
    } else {
        Err(Error::invalid_fields(errors))
    }
}
```

### Lire ce fichier

Il a quatre parties. Chacune répond à une question :

| Partie | Question |
|---|---|
| `struct Proposition` | Que doit envoyer la personne ? |
| `fn errors` | Quelles réponses sont acceptables ? |
| `struct PropositionPage` | Que faut-il pour dessiner la page ? |
| `afficher` et `recevoir` | Que faire quand on ouvre la page, puis quand on envoie ? |

Les champs, un par un :

| Champ | Type | Si la personne ne remplit rien |
|---|---|---|
| `titre` | `String` | Un texte vide, que votre règle refuse |
| `pages` | `Option<i64>` | `None` : la question est facultative |
| `rayon` | `i64` | Refusé : il faut un numéro |
| `urgent` | `bool` | `false` : une case non cochée |

Les règles :

| Morceau | Ce qu'il fait |
|---|---|
| `errors.push((…, …))` | Ajoute une erreur : le nom du champ, puis la phrase à montrer |
| `.trim().chars().count()` | Compte les lettres, sans les espaces au bord |
| `.is_some_and(\|pages\| pages < 1)` | « Si une réponse existe, est-elle trop petite ? » |
| `RAYONS.iter().all(…)` | « Aucun rayon ne porte ce numéro ? » Une liste affichée ne garantit rien : on peut envoyer `9` à la main |

La réception :

| Morceau | Ce qu'il fait |
|---|---|
| `Form { state, content }` | `state` garde les textes tapés, `content` est la proposition comprise, ou l'erreur |
| `content.and_then(verifier)` | Si les types sont bons, passe aux règles |
| `done(ADRESSE, avis)?` | Tout est bon : redirige avec un petit mot |
| `again(state, error, …)` | Quelque chose ne va pas : même page, mêmes réponses, avec les erreurs |

`deny_unknown_fields` refuse une question que vous n'avez pas posée. C'est une protection : personne ne peut glisser un `admin=true` dans l'envoi.

Votre page emploie deux bibliothèques, déjà choisies pour tout le projet :

```toml modifier interface/Cargo.toml
 askama.workspace = true
+axum.workspace = true
 imbolo-admin.workspace = true
 imbolo-runtime.workspace = true
+serde.workspace = true
```

## Dessiner le formulaire

```html fichier interface/templates/proposition.html
{% extends "gabarits/page.html" %}
{% import "composants.html" as ui %}

{% block titre %}Proposer un livre{% endblock %}

{% block contenu %}
<h1>Proposer un livre</h1>
{% if frame.notice() == "recue" %}
{% call ui::alerte("succes", "Merci. Nous répondons sous dix jours.") %}{% endcall %}
{% else if frame.notice() == "urgente" %}
{% call ui::alerte("succes", "Merci. Nous répondons sous deux jours.") %}{% endcall %}
{% endif %}
<form class="formulaire" method="post">
  {% if !form.message().is_empty() %}{% call ui::alerte("erreur", form.message()) %}{% endcall %}{% endif %}
  {% call ui::champ(form, "titre", "Titre du livre") %}{% endcall %}
  {% call ui::champ(form, "courriel", "Votre adresse", "email", aide="Pour vous répondre", remplissage="email") %}{% endcall %}
  {% call ui::champ(form, "pages", "Nombre de pages", "number", requis=false) %}{% endcall %}
  {% call ui::choix(form, "rayon", "Rayon", rayons) %}{% endcall %}
  {% call ui::case(form, "urgent", "J'en ai besoin pour un examen") %}{% endcall %}
  {% call ui::bouton("Envoyer la proposition") %}{% endcall %}
</form>
{% endblock %}
```

### Lire ce gabarit

| Morceau | Ce qu'il fait |
|---|---|
| `method="post"` | Envoie les réponses dans le corps de la demande, pas dans l'adresse |
| Pas d'`action` | Sans elle, le formulaire revient à la même adresse |
| `frame.notice()` | Le petit mot laissé par `done`. Vide la plupart du temps |
| `form.message()` | L'erreur générale, au-dessus des champs |
| `ui::champ(form, "titre", …)` | Un champ complet : libellé, saisie, valeur gardée, erreur |
| `"email"`, `"number"` | Le clavier adapté sur un téléphone, et une première vérification du navigateur |
| `aide="…"` | Une phrase sous le libellé |
| `remplissage="email"` | Permet au navigateur de proposer l'adresse déjà connue |
| `requis=false` | Montre « (facultatif) » |

Le nom entre guillemets, `"titre"`, est le même que dans la structure Rust. C'est lui qui relie les deux.

```rust modifier interface/src/lib.rs
 pub mod project;
+mod proposition;
 mod salles;
```

```rust modifier interface/src/lib.rs
     let routes = nouveautes::attach(routes);
+    let routes = proposition::attach(routes);
```

```bash serveur
fw serve
```

Ouvrez `http://127.0.0.1:3000/proposition` et envoyez la page vide, puis presque juste, puis juste.

## Ce qui se passe quand c'est faux

Envoyons des réponses fausses sans passer par le navigateur :

```bash requete
curl -s -w '\n%{http_code}\n' http://127.0.0.1:3000/proposition \
  -d 'titre=Le fleuve&courriel=moi&pages=beaucoup&rayon=' | grep -E 'champ-erreur|value="Le|^4'
```

```text attendu
value="Le fleuve"
pages-erreur
rayon-erreur
422
```

Deux choses à voir :

1. « Le fleuve » est toujours là. La personne ne retape pas ce qui était bon.
2. « beaucoup » n'est pas un nombre, et le rayon est vide : les deux erreurs arrivent **ensemble**.

L'adresse sans `@` n'est pas encore signalée, car Imbolo travaille en deux temps. Il lit d'abord les types. Vos règles passent ensuite, quand toutes les valeurs existent.

```bash requete
curl -s http://127.0.0.1:3000/proposition -d 'titre=L&courriel=moi&pages=-3&rayon=9' | grep -o 'message" id="[^<]*'
```

```text attendu
écrivez au moins deux lettres
il manque le signe @
un livre a au moins une page
rayon inconnu
```

## Ce qui se passe quand c'est juste

```bash requete
curl -s -o /dev/null -w '%{http_code} vers %{redirect_url}\n' http://127.0.0.1:3000/proposition \
  -d 'titre=Le fleuve&courriel=moi@example.org&pages=&rayon=1&urgent=on'
```

```text attendu
303 vers http://127.0.0.1:3000/proposition?avis=urgente
```

La réponse n'est pas une page, mais « allez voir ailleurs ». Pourquoi ? Sans cela, actualiser la page enverrait le formulaire une deuxième fois.

> **Dans la vie.** Après l'envoi d'un colis, on vous donne un reçu et vous quittez le guichet. Si vous revenez relire le reçu, un deuxième colis ne part pas.

| Fonction | Rôle |
|---|---|
| `done("/page", "recue")` | Redirige, et `frame.notice()` vaut `recue` à l'arrivée |
| `go_to("/page")` | Redirige sans message |
| `again(state, error, …)` | Rend la même page, avec la saisie et les erreurs |

Si la panne ne vient pas de la personne, par exemple une base arrêtée, `again` ne montre pas le formulaire : il laisse la place à la page d'erreur.

## Du texte vers une valeur Rust

Un formulaire n'envoie que du texte. Le type choisi dit comment le lire :

| Type Rust | Reçu | Lu |
|---|---|---|
| `String` | `Le fleuve` | Le texte. Vide reste vide : à vous de le refuser |
| `i64`, `u32`, `f64` | `12` | Le nombre. Vide : « est obligatoire » |
| `Option<i64>` | rien ou vide | `None` |
| `Option<String>` | vide | `None` |
| `bool` | case cochée ou absente | `true` ou `false` |
| `Option<bool>` | `true`, `false` ou vide | Oui, non ou pas de réponse |
| `Date` | `2026-07-14` | Un jour |
| `Instant` | `2026-07-14T09:30` | Un moment, dans le fuseau de la page |

Une case décochée n'envoie **rien**. Imbolo le sait, et lit `false`.

## Tous les champs, toutes leurs options

`ui::champ(form, nom, libellé, genre, aide, requis, remplissage)`. Seuls les trois premiers sont obligatoires.

| Option | Valeurs | Sans rien |
|---|---|---|
| `genre` | `text`, `email`, `number`, `date`, `datetime-local`, `tel`, `url`, `password` | `text` |
| `aide` | Une phrase sous le libellé | Aucune |
| `requis` | `true`, `false` | `true` |
| `remplissage` | `email`, `name`, `new-password`, `current-password`, `one-time-code` | `off` |

`requis` prévient dans le navigateur. `remplissage` aide le navigateur à proposer la bonne valeur. Un mot de passe n'est jamais réaffiché.

| Composant | Côté Rust |
|---|---|
| `champ` | `String`, nombre, date, avec ou sans `Option` |
| `case` | `bool` |
| `oui_non` | `Option<bool>` |
| `choix` | `i64` ou `Option<i64>`, et une liste de `Choice` |
| `fichier` | Voir [Recevoir des fichiers](/imbolo/fichiers/) |

Dans un gabarit à vous, `form` répond à quatre questions :

| Écriture | Donne |
|---|---|
| `form.value("titre")` | Ce que la personne a écrit |
| `form.error("titre")` | L'erreur de ce champ, ou rien |
| `form.message()` | L'explication générale, ou rien |
| `form.is_checked("urgent")` | Vrai si la case est cochée |

## Un vrai formulaire, jusqu'à la base

Celui des auteurs est déjà écrit. Ouvrez `modules/catalogue/src/adapters/http/auteur_pages.rs`, et cherchez `create` :

```rust
async fn create(
    State(service): Service,
    frame: Frame,
    Form { state, content }: Form<AuteurRequest>,
) -> Result<Response> {
    let saved = match content {
        Ok(request) => service.create(request.into()).await,
        Err(error) => Err(error),
    };
    match saved {
        Ok(_) => Ok(done(LIST, "cree")?.into_response()),
        Err(error) => again(state, error, |form| FormPage::new(frame, form, None)),
    }
}
```

| Morceau | Ce qu'il fait |
|---|---|
| `State(service)` | Le service des auteurs, celui de l'API |
| `Form<AuteurRequest>` | Les réponses, avec la même forme que le JSON de l'API |
| `match content` | Les types sont-ils bons ? Si oui, on appelle le service. Sinon, on garde l'erreur |
| `service.create(…)` | Vérifie les règles et enregistre |
| `match saved` | Enregistré : un reçu. Refusé : la même feuille, avec les erreurs |

Il n'y a pas de `fn errors` ici : les règles sont dans le [modèle](/notions/modele/). Voici le voyage d'un nom oublié :

```schema
Le nom est vide : l'aller et le retour
Le navigateur : envoie nom= et la date
Le contrôleur : lit le formulaire et appelle le service
Le modèle : répond « nom : est obligatoire »
Le service : refuse, rien n'est enregistré
Le contrôleur : appelle again avec la saisie et l'erreur
Le gabarit : montre la date tapée, et l'erreur sous le nom
```

```bash requete
curl -s -b ../moi.txt http://127.0.0.1:3000/catalogue/pages/auteurs \
  -d 'nom=&naissance=1980-05-01' | grep -oE 'message" id="[^<]*|value="1980[^"]*'
```

```text attendu
nom-erreur
value="1980-05-01
```

## Modifier : un formulaire déjà rempli

Pour corriger une fiche, on part des valeurs enregistrées au lieu d'une feuille vide :

```rust
let form = FormState::filled([
    ("titre", livre.titre),
    ("pages", livre.pages.to_string()),
]);
```

`fw generate resource` écrit cela pour vous : liste, ajout, modification, suppression. Lisez le fichier créé, il emploie exactement ce que vous venez d'apprendre.

## L'erreur classique : faire confiance au navigateur

« J'ai mis `required`, donc le titre ne peut pas être vide. » Vous venez de prouver le contraire avec `curl` : il n'a jamais lu ce mot.

| Contrôle | À quoi il sert |
|---|---|
| Dans le navigateur | Prévenir vite, avant l'envoi |
| Dans Rust | Protéger. C'est le seul qui compte |

Un autre site ne peut pas non plus envoyer ce formulaire à la place de la personne. Imbolo compare l'origine de chaque envoi, sans rien à écrire. Cette attaque s'appelle **CSRF**. La leçon suivante l'explique et la montre.

## Exercice : confirmer l'adresse

Ajoutez un champ « Retapez votre adresse ». S'il est différent du premier, l'erreur s'affiche sous ce nouveau champ.

1. Ajoutez `confirmation` à la structure.
2. Ajoutez la règle.
3. Ajoutez le champ dans le gabarit.

<details>
<summary>Voir la solution</summary>

```rust modifier interface/src/proposition.rs
     courriel: String,
+    confirmation: String,
     pages: Option<i64>,
```

```rust modifier interface/src/proposition.rs
+        if self.confirmation != self.courriel {
+            errors.push(("confirmation", "les deux adresses sont différentes"));
+        }
         if self.pages.is_some_and(|pages| pages < 1) {
```

```html modifier interface/templates/proposition.html
+  {% call ui::champ(form, "confirmation", "Retapez votre adresse", "email") %}{% endcall %}
   {% call ui::champ(form, "pages", "Nombre de pages", "number", requis=false) %}{% endcall %}
```

Le nom est le même aux trois endroits : dans la structure, dans la règle, dans le gabarit. C'est ce nom qui relie l'erreur à son champ.

</details>

<!-- verifier
curl -s http://127.0.0.1:3000/proposition -d 'titre=Le fleuve&courriel=a@b.fr&confirmation=c@b.fr&pages=&rayon=1' | grep 'les deux adresses sont différentes'
test "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:3000/proposition -d 'titre=Le fleuve&courriel=a@b.fr&confirmation=a@b.fr&pages=&rayon=1')" = 303
test "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:3000/proposition -d 'titre=Le fleuve&courriel=a@b.fr&confirmation=a@b.fr&pages=&rayon=1&admin=true')" = 422
-->

```bash execute
cargo fmt --all
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Ajouter les propositions"
```

## À retenir

1. Une structure décrit les réponses, le type dit comment les lire.
2. `again` rend la feuille avec ses erreurs, `done` donne le reçu.
3. Le navigateur prévient, Rust protège.
