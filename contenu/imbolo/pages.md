+++
titre = "Écrire ses propres pages"
resume = "Ajouter une page, y placer des valeurs venues de Rust, puis lire un formulaire."
minutes = 40
+++

## Une page, trois morceaux

Cette leçon continue le projet `ma-boutique`. Toutes les commandes se lancent depuis son dossier.

> **Dans la vie.** Au restaurant, il y a l'adresse de la table, la cuisine qui prépare, et l'assiette dressée qui arrive devant vous. Une page web a les mêmes trois morceaux.

```schema
Une page, de l'adresse à l'écran
La route : l'adresse, et qui a le droit de l'ouvrir
La fonction : prépare les valeurs, en Rust
Le gabarit : les met en forme, en HTML
```

Nous allons ajouter les horaires de la boutique, puis un petit calcul de frais de port.

## Le gabarit

Créez ce fichier. Son chemin est écrit au-dessus du code :

```html fichier interface/templates/horaires.html
{% extends "gabarits/page.html" %}
{% import "composants.html" as ui %}

{% block titre %}Horaires{% endblock %}

{% block contenu %}
<h1>Horaires</h1>
{% call ui::tableau("Horaires de la boutique") %}
  <thead>
    <tr><th scope="col">Jour</th><th scope="col">Ouverture</th></tr>
  </thead>
  <tbody>
    {% for horaire in horaires %}
    <tr><td>{{ horaire.jour }}</td><td>{{ horaire.heures }}</td></tr>
    {% endfor %}
  </tbody>
{% endcall %}
{% endblock %}
```

| Écriture | Effet |
|---|---|
| `{% extends … %}` | Reprend le cadre commun : barre du haut, styles, titre |
| `{% block contenu %}` | Remplit l'emplacement prévu dans ce cadre |
| `{% for … %}` | Répète un morceau, comme `for` en Rust |
| `{{ … }}` | Affiche une valeur |
| `{% call ui::tableau(…) %}` | Emploie un composant déjà dessiné |

> **Dans la vie.** Un papier à en-tête porte déjà le logo et l'adresse. Vous écrivez seulement le corps de la lettre.

## La fonction et la route

Rangeons nos pages dans un nouveau fichier :

```rust fichier interface/src/boutique.rs
//! Pages écrites pour la boutique.

use askama::Template;
use imbolo_runtime::access::{Access, Routes};
use imbolo_runtime::page::{Frame, Page};

struct Horaire {
    jour: &'static str,
    heures: &'static str,
}

#[derive(Template)]
#[template(path = "horaires.html")]
struct HorairesPage {
    frame: Frame,
    horaires: [Horaire; 2],
}

/// Ajoute les pages de la boutique.
pub fn attach(routes: Routes) -> Routes {
    routes.page("/horaires", Access::Public, horaires)
}

async fn horaires(frame: Frame) -> Page<HorairesPage> {
    Page(HorairesPage {
        frame,
        horaires: [
            Horaire {
                jour: "Du mardi au samedi",
                heures: "9 h à 19 h",
            },
            Horaire {
                jour: "Dimanche",
                heures: "9 h à 13 h",
            },
        ],
    })
}
```

`HorairesPage` est la liste des valeurs dont le gabarit a besoin. `frame` contient ce qui sert au cadre, comme la personne connectée.

`Access::Public` ouvre la page à tout le monde. Cette règle est obligatoire : on ne peut pas publier une page en oubliant de dire qui la voit.

Il reste à brancher ce fichier :

```rust modifier interface/src/lib.rs
 mod bienvenue;
+mod boutique;
 pub mod project;
```

```rust modifier interface/src/lib.rs
     let routes = bienvenue::attach(routes);
+    let routes = boutique::attach(routes);
```

Lancez l'application et ouvrez `http://127.0.0.1:3000/horaires` :

```bash serveur
fw serve
```

<!-- verifier
curl -sf -H 'Accept: text/html' http://127.0.0.1:3000/horaires | grep -F '<td>Dimanche</td>'
-->

## L'erreur classique : un nom mal écrit

Écrivez `{{ horaire.heure }}` sans `s` et enregistrez. L'application ne démarre pas :

```text
error[E0609]: no field `heure` on type `&Horaire`
```

Le gabarit est vérifié pendant la compilation. Une faute dans un nom se voit donc chez vous, jamais chez vos visiteurs. Remettez le `s` avant de continuer.

## Lire un formulaire

Maintenant, une page qui écoute. La personne indique le montant de sa commande et reçoit les frais de port.

```html fichier interface/templates/livraison.html
{% extends "gabarits/page.html" %}
{% import "composants.html" as ui %}

{% block titre %}Livraison{% endblock %}

{% block contenu %}
<h1>Frais de livraison</h1>
{% if let Some(frais) = frais %}
{% call ui::alerte("succes", "Livraison : " ~ frais ~ " €") %}{% endcall %}
{% endif %}
<form class="formulaire" method="post">
  {% call ui::champ(form, "montant", "Montant en euros", "number") %}{% endcall %}
  {% call ui::bouton("Calculer") %}{% endcall %}
</form>
{% endblock %}
```

Le composant `champ` fait beaucoup pour vous : le libellé, la valeur déjà saisie et l'erreur sous le champ.

Côté Rust, une structure décrit ce que l'on attend. `Deserialize` sait la remplir à partir du formulaire :

```rust modifier interface/src/boutique.rs
 use askama::Template;
+use axum::response::{IntoResponse, Response};
+use imbolo_runtime::Result;
 use imbolo_runtime::access::{Access, Routes};
-use imbolo_runtime::page::{Frame, Page};
+use imbolo_runtime::input::{Form, FormState};
+use imbolo_runtime::page::{Frame, Page, again};
+use serde::Deserialize;
```

```rust modifier interface/src/boutique.rs
 /// Ajoute les pages de la boutique.
 pub fn attach(routes: Routes) -> Routes {
-    routes.page("/horaires", Access::Public, horaires)
+    routes
+        .page("/horaires", Access::Public, horaires)
+        .page("/livraison", Access::Public, livraison)
+        .action("/livraison", Access::Public, calculer)
+}
+
+#[derive(Deserialize)]
+struct Commande {
+    montant: u32,
+}
+
+#[derive(Template)]
+#[template(path = "livraison.html")]
+struct LivraisonPage {
+    frame: Frame,
+    form: FormState,
+    frais: Option<u32>,
+}
+
+async fn livraison(frame: Frame) -> Page<LivraisonPage> {
+    Page(LivraisonPage {
+        frame,
+        form: FormState::default(),
+        frais: None,
+    })
+}
+
+async fn calculer(frame: Frame, Form { state, content }: Form<Commande>) -> Result<Response> {
+    match content {
+        Ok(commande) => {
+            let frais = Some(frais_de_port(commande.montant));
+            let page = LivraisonPage {
+                frame,
+                form: state,
+                frais,
+            };
+            Ok(Page(page).into_response())
+        }
+        Err(error) => again(state, error, |form| LivraisonPage {
+            frame,
+            form,
+            frais: None,
+        }),
+    }
+}
+
+/// La livraison est offerte à partir de 50 euros.
+fn frais_de_port(montant: u32) -> u32 {
+    if montant >= 50 { 0 } else { 5 }
 }
```

`interface` a besoin de deux bibliothèques, déjà choisies pour tout le projet :

```toml modifier interface/Cargo.toml
 askama.workspace = true
+axum.workspace = true
 imbolo-runtime.workspace = true
+serde.workspace = true
```

| Morceau | Rôle |
|---|---|
| `.page` | Montrer : la personne ouvre l'adresse |
| `.action` | Agir : la personne envoie le formulaire |
| `content` | La saisie lue, ou l'erreur |
| `state` | Ce que la personne avait tapé, pour ne pas le perdre |
| `again` | Réaffiche la page avec les erreurs au bon endroit |

> **Dans la vie.** À la mairie, il manque une date sur votre formulaire. Une bonne personne au guichet vous le rend avec la case entourée. Une mauvaise le jette et vous en donne un vierge. `again` est la première.

Relancez `fw serve`, ouvrez `/livraison`, essayez `30`, puis laissez le champ vide avec un outil qui ne vérifie rien, comme `curl` :

```bash requete
curl -s http://127.0.0.1:3000/livraison -H 'Accept: text/html' -d 'montant=' | grep 'champ-erreur'
```

<!-- verifier
curl -sf http://127.0.0.1:3000/livraison -d 'montant=30' | grep 'Livraison : 5 €'
curl -sf http://127.0.0.1:3000/livraison -d 'montant=50' | grep 'Livraison : 0 €'
-->

Le navigateur aide la personne, mais il ne protège pas l'application : tout le monde peut envoyer n'importe quoi. C'est toujours Rust qui vérifie.

## Remplacer la page d'accueil

La page de bienvenue a fait son travail. Écrivez la vôtre à la place, dans le même fichier :

```html fichier interface/templates/accueil.html
{% extends "gabarits/page.html" %}
{% import "composants.html" as ui %}

{% block titre %}Accueil{% endblock %}

{% block contenu %}
<h1>Bienvenue dans ma boutique</h1>
<p>Des objets choisis un par un, préparés à la main.</p>
<div class="actions">
  {% call ui::lien_bouton("/horaires", "Voir les horaires") %}{% endcall %}
  {% call ui::lien_bouton("/livraison", "Calculer la livraison", "secondaire") %}{% endcall %}
</div>
{% endblock %}
```

<!-- verifier
curl -sf http://127.0.0.1:3000/ | grep -F 'Voir les horaires'
-->

Pour changer les couleurs de tout le site, un seul fichier suffit : `interface/styles/tokens.css`.

## Exercice : une page « Nous trouver »

Ajoutez une page `/contact` qui affiche l'adresse de la boutique.

1. Créez `interface/templates/contact.html` avec un titre et un paragraphe.
2. Ajoutez une structure `ContactPage`, qui contient seulement `frame`.
3. Ajoutez la fonction et la route.

<details>
<summary>Voir la solution</summary>

```html fichier interface/templates/contact.html
{% extends "gabarits/page.html" %}

{% block titre %}Nous trouver{% endblock %}

{% block contenu %}
<h1>Nous trouver</h1>
<p>12, rue des Ateliers.</p>
{% endblock %}
```

```rust modifier interface/src/boutique.rs
         .page("/horaires", Access::Public, horaires)
+        .page("/contact", Access::Public, contact)
```

```rust modifier interface/src/boutique.rs
+#[derive(Template)]
+#[template(path = "contact.html")]
+struct ContactPage {
+    frame: Frame,
+}
+
+async fn contact(frame: Frame) -> Page<ContactPage> {
+    Page(ContactPage { frame })
+}
+
 /// La livraison est offerte à partir de 50 euros.
```

Même une page sans calcul a sa structure : le cadre commun a besoin de `frame`.

</details>

<!-- verifier
curl -sf http://127.0.0.1:3000/contact | grep -F 'rue des Ateliers'
-->

Terminez par un contrôle :

```bash execute
fw check --skip audit
```

## À retenir

1. Une page est une route, une fonction et un gabarit.
2. Chaque route dit qui peut l'ouvrir.
3. Un nom faux dans un gabarit est refusé à la compilation.
4. Un formulaire refusé garde la saisie et montre l'erreur près du champ.
