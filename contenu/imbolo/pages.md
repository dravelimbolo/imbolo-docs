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

### Lire ce fichier

| Morceau | Ce qu'il fait |
|---|---|
| `use …` | Les outils employés plus bas. Rust veut savoir d'où vient chaque nom |
| `struct Horaire` | Une ligne du tableau : un jour et des heures |
| `&'static str` | Un texte écrit dans le programme, qui ne change jamais |
| `#[derive(Template)]` | « Cette structure sait se transformer en page » |
| `#[template(path = "horaires.html")]` | Le gabarit à employer |
| `[Horaire; 2]` | Exactement deux horaires. Pour un nombre inconnu, on écrit `Vec<Horaire>` |
| `routes.page("/horaires", …)` | Quand quelqu'un ouvre cette adresse, appelle la fonction `horaires` |
| `async fn horaires(frame: Frame)` | La fonction. Imbolo prépare `frame` et le lui donne |
| `Page(…)` | Remplit le gabarit et envoie le HTML |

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

### Suivre une saisie, étape par étape

La personne tape `30` et clique sur « Calculer ». Voici ce que fait `calculer` :

| Morceau | Ce qui se passe |
|---|---|
| `Form { state, content }` | Imbolo lit la saisie et la range en deux : le texte tapé, et la `Commande` comprise |
| `match content` | Deux chemins : la saisie est bonne, ou elle ne l'est pas |
| `Ok(commande)` | `montant` est bien un nombre. On calcule les frais, et on montre la page avec `Some(5)` |
| `Err(error)` | `montant` est vide ou n'est pas un nombre. `again` montre la même page, avec l'erreur |
| `\|form\| LivraisonPage { … }` | Une petite fonction sans nom : « voici comment refaire la page avec ce formulaire » |
| `.into_response()` | Les deux chemins doivent rendre le même type. Celui-ci convient à tous |

`Option<u32>` évite de mentir. Avant le calcul, il n'y a pas de frais : c'est `None`, et non zéro. Zéro veut dire « livraison offerte ».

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

La page de bienvenue s'adresse à vous, qui programmez. La vôtre s'adresse à vos clients.

> **Dans la vie.** La vitrine d'un magasin ne montre pas les plans du bâtiment. Elle montre un beau décor, trois objets, et où est la porte.

```schema
Ce que montre notre accueil
Le décor : un titre devant une rivière, la nuit
Les portes : des boutons vers les pages utiles
Les objets : trois dessins, pour donner envie
```

Le décor est déjà dans votre projet, avec la page de bienvenue. Téléchargez les trois dessins :

```bash execute
curl -fsSL --retry 5 --fail-early "{{imbolo}}/raw/{{revision}}/examples/boutique/interface/styles/images/{chaise,lampe,vase}.svg" \
  --create-dirs -o "interface/styles/objets/#1.svg"
```

`--retry 5` essaie de nouveau si le réseau a un hoquet. `--fail-early` s'arrête au premier dessin manquant, au lieu de continuer en silence.

Écrivez votre page à la place de l'ancienne, dans le même fichier :

```html fichier interface/templates/accueil.html
{% extends "gabarits/page.html" %}
{% import "composants.html" as ui %}

{% block titre %}Accueil{% endblock %}

{% block contenu %}
<section class="devanture">
<h1>Bienvenue dans ma boutique</h1>
<p>Des objets choisis un par un, préparés à la main.</p>
<div class="actions">
  {% call ui::lien_bouton("/horaires", "Voir les horaires") %}{% endcall %}
  {% call ui::lien_bouton("/livraison", "Calculer la livraison", "secondaire") %}{% endcall %}
</div>
</section>
<div class="objets">
  <figure><img src="/objets/chaise.svg" alt="" width="320" height="240"><figcaption>Chaise</figcaption></figure>
  <figure><img src="/objets/lampe.svg" alt="" width="320" height="240"><figcaption>Lampe</figcaption></figure>
  <figure><img src="/objets/vase.svg" alt="" width="320" height="240"><figcaption>Vase</figcaption></figure>
</div>
{% endblock %}
```

| Morceau | Ce qu'il fait |
|---|---|
| `class="devanture"` | Le nom que le fichier de style emploie pour poser le décor |
| `ui::lien_bouton(…)` | Un lien dessiné comme un bouton. Le premier est plein, le second est `secondaire` |
| `<figure>` et `<figcaption>` | Un dessin et sa légende, liés l'un à l'autre |
| `width` et `height` | Gardent la place du dessin avant qu'il arrive : la page ne saute pas |

`alt=""` dit aux lecteurs d'écran de passer le dessin : le mot écrit dessous suffit.

La mise en forme va dans son propre fichier. `var(--couleur-texte)` veut dire « la couleur de texte du site » :

```css fichier interface/styles/accueil.css
/* Page d'accueil de la boutique. */
.devanture {
  display: grid;
  align-content: start;
  gap: var(--espace-4);
  min-height: 30rem;
  padding: var(--espace-12) var(--espace-8);
  border-radius: var(--arrondi);
  background: var(--couleur-surface) url("/bienvenue/paysage-nuit.svg") bottom / 100% 14rem no-repeat;
}

.devanture h1 {
  font-size: clamp(2rem, 6vw, 3.5rem);
  letter-spacing: -0.03em;
}

.objets {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
  gap: var(--espace-6);
  margin-top: var(--espace-8);
}

.objets figure {
  margin: 0;
}

.objets img {
  display: block;
  width: 100%;
  height: auto;
  border-radius: var(--arrondi);
  background: #b0c7ae;
}

.objets figcaption {
  margin-top: var(--espace-3);
  font-size: var(--texte-section);
  font-weight: 600;
}

@media (max-width: 40rem) {
  .devanture {
    padding: var(--espace-8) var(--espace-4) 12rem;
    background-size: 100% 10rem;
  }
}
```

Rust place ces fichiers dans le programme, puis les sert :

```rust modifier interface/src/boutique.rs
     routes
         .page("/horaires", Access::Public, horaires)
+        .asset("/accueil.css", "text/css; charset=utf-8", STYLES)
+        .asset("/objets/chaise.svg", "image/svg+xml", CHAISE)
+        .asset("/objets/lampe.svg", "image/svg+xml", LAMPE)
+        .asset("/objets/vase.svg", "image/svg+xml", VASE)
```

```rust modifier interface/src/boutique.rs
+const STYLES: &str = include_str!("../styles/accueil.css");
+const CHAISE: &str = include_str!("../styles/objets/chaise.svg");
+const LAMPE: &str = include_str!("../styles/objets/lampe.svg");
+const VASE: &str = include_str!("../styles/objets/vase.svg");
+
 /// Ajoute les pages de la boutique.
```

Le cadre commun demande ce style sur l'accueil, au lieu de celui de la page de bienvenue :

```html modifier interface/templates/gabarits/page.html
-  {% if frame.is_current("/") %}<link rel="stylesheet" href="/bienvenue/bienvenue.css"><script src="/bienvenue/copier.js" defer></script>{% endif %}
+  {% if frame.is_current("/") %}<link rel="stylesheet" href="/accueil.css">{% endif %}
```

<!-- verifier
curl -sf http://127.0.0.1:3000/ | grep -F 'href="/accueil.css"'
for f in accueil.css objets/chaise.svg objets/lampe.svg objets/vase.svg bienvenue/paysage-nuit.svg; do curl -sf -o /dev/null "http://127.0.0.1:3000/$f"; done
-->

## Choisir le mode sombre

Un projet neuf suit le réglage de chaque appareil : clair ou sombre. Notre décor est une nuit, alors nous voulons le sombre pour tout le monde.

Toutes les couleurs du site sont dans `interface/styles/tokens.css`. Deux lignes suffisent pour changer de mode :

```css modifier interface/styles/tokens.css
-  color-scheme: light dark;
+  color-scheme: dark;
```

```css modifier interface/styles/tokens.css
-@media (prefers-color-scheme: dark) {
+@media screen {
```

`screen` veut dire « sur un écran ». La palette claire, écrite plus haut dans le fichier, sert encore pour une page imprimée : personne ne veut une feuille toute noire.

Donnons ensuite aux couleurs sombres le vert de la rivière :

```css modifier interface/styles/tokens.css
-    --couleur-fond: #181818;
-    --couleur-surface: #222222;
-    --couleur-texte: #ececec;
-    --couleur-texte-discret: #b4b4b4;
-    --couleur-separateur: #3d3d3d;
-    --couleur-bordure: #8c8c8c;
-    --couleur-action: #ececec;
-    --couleur-action-survol: #cfcfcf;
-    --couleur-action-texte: #181818;
-    --couleur-secondaire: #222222;
-    --couleur-secondaire-survol: #181818;
-    --couleur-secondaire-bordure: #8c8c8c;
-    --couleur-barre: #222222;
-    --couleur-barre-texte: #ececec;
-    --couleur-focus: #99c1f1;
+    --couleur-fond: #0b1c19;
+    --couleur-surface: #102825;
+    --couleur-texte: #ecf5f0;
+    --couleur-texte-discret: #b6ccc2;
+    --couleur-separateur: #35534b;
+    --couleur-bordure: #80a89b;
+    --couleur-action: #5cc4a4;
+    --couleur-action-survol: #8dddc0;
+    --couleur-action-texte: #0b1c19;
+    --couleur-secondaire: #102825;
+    --couleur-secondaire-survol: #0b1c19;
+    --couleur-secondaire-bordure: #80a89b;
+    --couleur-barre: #102825;
+    --couleur-barre-texte: #ecf5f0;
+    --couleur-focus: #8dddc0;
```

Chaque couleur a un rôle, pas un endroit. Les pages que vous ajouterez plus tard prendront donc ces couleurs toutes seules. Et si un texte devenait trop pâle sur son fond, un test du projet le refuserait.

<!-- verifier
curl -sf http://127.0.0.1:3000/styles.css | grep -F '@media screen'
-->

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
