+++
titre = "Les gabarits"
resume = "Écrire du HTML qui affiche des valeurs, choisit, répète et partage un cadre commun."
minutes = 30
+++

## Une lettre à trous

> **Dans la vie.** Une mairie envoie mille convocations. Elle n'écrit pas mille lettres : elle en écrit une, avec des trous pour le nom et la date.

Un **gabarit** est cette lettre. Rust fournit les valeurs, le gabarit les place.

```schema
De Rust à l'écran
La structure Rust : la liste des trous à remplir
Le gabarit : le texte, avec les trous
La page : le HTML envoyé au navigateur
```

Imbolo emploie **Askama**.

## Une page qui montre tout

```html fichier interface/templates/nouveautes.html
{% extends "gabarits/page.html" %}

{% block titre %}Nouveautés{% endblock %}

{% block contenu %}
{# Ce texte n'est jamais envoyé au navigateur. #}
<h1>Nouveautés</h1>
{% if livres.is_empty() %}
<p>Rien de neuf cette semaine.</p>
{% else %}
<p>{{ total }} {{ frame.count(total, "nouveau livre", "nouveaux livres") }}</p>
<ol>
  {% for livre in livres %}
  <li>
    {{ loop.index }}. {{ livre.titre }}
    {% match livre.note %}
    {% when Some with (note) %}: {{ note }}
    {% when None %}: pas encore de note
    {% endmatch %}
  </li>
  {% endfor %}
</ol>
{% endif %}
{% endblock %}
```

```rust fichier interface/src/nouveautes.rs
//! Les livres arrivés cette semaine.

use askama::Template;
use imbolo_runtime::access::{Access, Routes};
use imbolo_runtime::page::{Frame, Page};

struct Nouveaute {
    titre: &'static str,
    note: Option<&'static str>,
}

#[derive(Template)]
#[template(path = "nouveautes.html")]
struct NouveautesPage {
    frame: Frame,
    livres: Vec<Nouveaute>,
    total: u64,
}

/// Ajoute la page des nouveautés.
pub fn attach(routes: Routes) -> Routes {
    routes.page("/nouveautes", Access::Public, nouveautes)
}

async fn nouveautes(frame: Frame) -> Page<NouveautesPage> {
    let livres = vec![
        Nouveaute {
            titre: "Le fleuve",
            note: Some("un départ en pirogue"),
        },
        Nouveaute {
            titre: "Contes <du soir>",
            note: None,
        },
    ];
    Page(NouveautesPage {
        frame,
        total: 2,
        livres,
    })
}
```

```rust modifier interface/src/lib.rs
 mod bienvenue;
+mod nouveautes;
 pub mod project;
```

```rust modifier interface/src/lib.rs
     let routes = salles::attach(routes);
+    let routes = nouveautes::attach(routes);
```

```bash serveur
fw serve
```

```bash requete
curl -s http://127.0.0.1:3000/nouveautes | grep -A 16 '<h1>'
```

```text attendu
2 nouveaux livres
1. Le fleuve
: un départ en pirogue
: pas encore de note
```

### Lire cette page, ligne par ligne

| Ligne | Ce qu'elle fait |
|---|---|
| `{% extends "gabarits/page.html" %}` | Reprend le cadre commun : menu, styles, pied de page |
| `{% block contenu %}` | Ouvre l'emplacement que cette page remplit |
| `{% if livres.is_empty() %}` | Choisit : une phrase s'il n'y a rien, la liste sinon |
| `{{ total }}` | Affiche une valeur de la structure `NouveautesPage` |
| `{% for livre in livres %}` | Répète le morceau suivant pour chaque livre |
| `{% match livre.note %}` | Une note est peut-être absente : on prévoit les deux cas |
| `{% endfor %}`, `{% endif %}` | Ferment ce qui a été ouvert. Chaque ordre a sa fin |

Le lien entre les deux fichiers est le **nom des champs**. `livres` et `total` existent dans la structure Rust, ils existent donc dans le gabarit. Rien d'autre n'y entre : pour afficher une valeur de plus, ajoutez d'abord un champ à la structure.

Pourquoi `match` pour la note ? Son type est `Option` : un texte, ou rien. L'afficher directement n'aurait pas de sens quand il n'y a rien. Le gabarit vous oblige à dire quoi montrer dans ce cas.

## Les signes à connaître

| Écriture | Rôle |
|---|---|
| `{{ valeur }}` | Afficher |
| `{% … %}` | Donner un ordre : choisir, répéter, reprendre un cadre |
| `{# … #}` | Écrire une note, jamais envoyée |

| Ordre | Exemple |
|---|---|
| Choisir | `{% if total > 0 %} … {% else if … %} … {% else %} … {% endif %}` |
| Valeur facultative | `{% if let Some(note) = note %} … {% endif %}` |
| Plusieurs cas | `{% match note %}{% when Some with (n) %} … {% when None %} … {% endmatch %}` |
| Répéter | `{% for livre in livres %} … {% endfor %}` |
| Nommer une valeur | `{% let nom = livre.titre %}` |
| Coller deux textes | `"Page " ~ numero` |
| Reprendre un cadre | `{% extends "gabarits/page.html" %}` |
| Remplir un emplacement du cadre | `{% block contenu %} … {% endblock %}` |
| Ajouter un morceau | `{% include "morceau.html" %}` |
| Employer un composant | `{% import "composants.html" as ui %}`, puis `{% call ui::bouton("Envoyer") %}{% endcall %}` |

Dans une boucle, `loop.index` compte à partir de 1, `loop.first` et `loop.last` disent si l'on est au bord.

## Ce que `frame` sait faire

Chaque page a un champ `frame`. Il sert au cadre, et à vous :

| Écriture | Donne |
|---|---|
| `frame.t("Bonjour")` | Le texte dans la langue de la personne |
| `frame.count(total, "livre", "livres")` | Le mot accordé avec ce nombre |
| `frame.shown(date)` | Une date ou une heure bien écrite |
| `frame.is_signed_in()` | Vrai si la personne est connectée |
| `frame.has_role("admin")` | Vrai si elle a ce rôle |
| `frame.allows(access)` | Vrai si elle passerait cette règle. Sert à montrer ou non un bouton |
| `frame.file(fiche.photo)` | Le nom d'un fichier joint, ou son absence |
| `frame.is_current("/hall")` | Vrai si cette page est ouverte |
| `frame.notice()` | L'action qui vient de réussir |
| `frame.lang()` | Le code de la langue, comme `fr` |

## La protection que vous n'écrivez pas

Regardez le second titre, « Contes <du soir> » :

```bash requete
curl -s http://127.0.0.1:3000/nouveautes | grep 'Contes'
```

```text attendu
Contes &#60;du soir&#62;
```

Les chevrons sont transformés. Un visiteur qui écrit du code dans son nom ne peut donc pas l'exécuter chez les autres. Cette attaque s'appelle **XSS**, et elle est fermée par défaut.

D'autres **filtres** changent un texte à l'affichage : majuscules, pluriel, texte coupé. La leçon suivante leur est consacrée.

Le filtre `|safe` enlève cette protection. Ne l'employez jamais sur un texte venu d'une personne.

## Quand le gabarit contient une erreur

Les gabarits sont vérifiés pendant la compilation. Écrivez `{{ livre.titer }}` et l'application ne démarre pas :

```text
error[E0609]: no field `titer` on type `&&Nouveaute`
```

| Message | Cause fréquente |
|---|---|
| `no field …` | Nom mal écrit, ou champ absent de la structure |
| `doesn't implement Display` | Une valeur `Option` affichée directement : employez `if let` ou `match` |
| `template not found` | Fichier absent de `templates`, ou chemin mal écrit |

> **Dans la vie.** Un correcteur relit la lettre avant l'envoi. Mieux vaut entendre parler de la faute ce soir que la voir imprimée mille fois.

## La syntaxe de Vue, si vous la préférez

Une équipe qui vient de Vue peut écrire ses pages du serveur avec ses habitudes. Le choix se fait à la création :

```bash
fw new autre-projet --interface serveur --gabarits vue
```

```html
<template>
  <Page titre="Nouveautés">
    <p v-if="livres.is_empty()">Rien de neuf cette semaine.</p>
    <ul v-else>
      <li v-for="livre in livres" :key="livre.titre">{{ livre.titre }}</li>
    </ul>
  </Page>
</template>
```

| Askama | Syntaxe de Vue |
|---|---|
| `{% if a %}` | `v-if="a"` |
| `{% else %}` | `v-else` |
| `{% for x in liste %}` | `v-for="x in liste"` |
| `href="{{ adresse }}"` | `:href="adresse"` |
| `{% call ui::bouton("Envoyer") %}{% endcall %}` | `<Bouton>Envoyer</Bouton>` |

C'est seulement une écriture : la page est toujours fabriquée par le serveur, sans JavaScript chez le visiteur.

## Exercice : marquer la première

Affichez « à la une » après le premier titre de la liste.

<details>
<summary>Voir la solution</summary>

```html modifier interface/templates/nouveautes.html
-    {{ loop.index }}. {{ livre.titre }}
+    {{ loop.index }}. {{ livre.titre }}{% if loop.first %} (à la une){% endif %}
```

</details>

<!-- verifier
test "$(curl -s http://127.0.0.1:3000/nouveautes | grep -c 'à la une')" = 1
curl -s http://127.0.0.1:3000/nouveautes | grep -F 'Le fleuve (à la une)'
-->

```bash execute
cargo fmt --all
git add --all
git commit --quiet --message "Ajouter les nouveautés"
```

## À retenir

1. `{{ }}` affiche, `{% %}` ordonne, `{# #}` note.
2. Le cadre commun s'écrit une fois, chaque page remplit ses emplacements.
3. Un nom faux empêche la compilation, un texte dangereux est neutralisé.
