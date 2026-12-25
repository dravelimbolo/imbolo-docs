+++
titre = "Les filtres des gabarits"
resume = "Majuscules, minuscules, pluriel, texte coupé, taille d'un fichier : transformer une valeur au moment de l'afficher."
minutes = 40
+++

## Le même texte, présenté autrement

> **Dans la vie.** Une photo garde ses couleurs, mais vous la regardez à travers des lunettes de soleil. La photo n'a pas changé. Vos lunettes, elles, changent ce que vous voyez.

Un **filtre** est cette paire de lunettes. Il s'écrit après une barre droite :

```html
{{ titre|upper }}
```

```schema
Le passage dans un filtre
La valeur : « le fleuve »
Le filtre : upper
À l'écran : « LE FLEUVE »
```

La valeur d'origine reste la même dans Rust et dans la base. Seul l'affichage change.

## Une page qui les essaie tous

```rust fichier interface/src/essai_filtres.rs
//! Les filtres des gabarits, essayés sur une même page.

use askama::Template;
use imbolo_runtime::access::{Access, Routes};
use imbolo_runtime::page::{Frame, Page};

/// Filtres écrits pour ce projet. Askama les cherche dans un module nommé `filters`.
mod filters {
    use std::fmt::Display;

    /// Prix en euros, à partir des centimes : `1250` devient `12,50 €`.
    #[askama::filter_fn]
    pub fn euros(centimes: &u32, _: &dyn askama::Values) -> askama::Result<String> {
        Ok(format!("{},{:02} €", centimes / 100, centimes % 100))
    }

    /// Place un texte entre deux signes.
    #[askama::filter_fn]
    pub fn entre<T: Display>(texte: T, _: &dyn askama::Values, signe: &str) -> askama::Result<String> {
        Ok(format!("{signe}{texte}{signe}"))
    }
}

#[derive(Template)]
#[template(path = "essai_filtres.html")]
struct FiltresPage {
    frame: Frame,
    titre: &'static str,
    resume: &'static str,
    auteurs: Vec<&'static str>,
    surnom: Option<&'static str>,
    sous_titre: &'static str,
    octets: u64,
    prix: u32,
}

/// Ajoute la page de démonstration.
pub fn attach(routes: Routes) -> Routes {
    routes.page("/essai-filtres", Access::Public, essai)
}

async fn essai(frame: Frame) -> Page<FiltresPage> {
    Page(FiltresPage {
        frame,
        titre: "le GRAND fleuve",
        resume: "Une pirogue part.\nElle ne revient pas <seule>.",
        auteurs: vec!["Aya", "Koffi", "Aya"],
        surnom: None,
        sous_titre: "",
        octets: 1_536_000,
        prix: 1250,
    })
}
```

```html fichier interface/templates/essai_filtres.html
{% extends "gabarits/page.html" %}

{% block titre %}Filtres{% endblock %}

{% block contenu %}
<h1>Filtres</h1>
<ul>
  <li>upper = {{ titre|upper }}</li>
  <li>lower = {{ titre|lower }}</li>
  <li>capitalize = {{ titre|capitalize }}</li>
  <li>title = {{ titre|title }}</li>
  <li>trim = [{{ "  bord  "|trim }}]</li>
  <li>center = [{{ "ici"|center(9) }}]</li>
  <li>truncate = {{ titre|truncate(8) }}</li>
  <li>wordcount = {{ titre|wordcount }}</li>
  <li>join = {{ auteurs|join(", ") }}</li>
  <li>unique = {% for auteur in auteurs|unique %}{{ auteur }} {% endfor %}</li>
  <li>reject = {% for auteur in auteurs|reject("Koffi") %}{{ auteur }} {% endfor %}</li>
  <li>assigned_or = {{ surnom|assigned_or("aucun surnom") }}, {{ sous_titre|assigned_or("sans sous-titre") }}</li>
  <li>pluralize = {% for n in [0, 1, 2] %}{{ n }} livre{{ n|pluralize("", "s") }} {% endfor %}</li>
  <li>count = {% for n in [0, 1, 2] %}{{ n }} {{ frame.count(*n, "livre", "livres") }} {% endfor %}</li>
  <li>filesizeformat = {{ octets|filesizeformat }}</li>
  <li>fmt = {{ 12.3456|fmt("{:.2}") }}</li>
  <li>urlencode = {{ "contes & légendes"|urlencode }}</li>
  <li>linebreaksbr = {{ resume|linebreaksbr }}</li>
  <li>euros = {{ prix|euros }}</li>
  <li>entre = {{ titre|entre("*") }}</li>
</ul>
{% endblock %}
```

| Fichier | Son rôle ici |
|---|---|
| `essai_filtres.rs` | Donne les valeurs d'origine, sans rien transformer |
| `essai_filtres.html` | Écrit une ligne par filtre : son nom, puis son résultat |

Dans la boucle du pluriel, `*n` enlève l'emprunt : `for` prête chaque nombre, et `frame.count` veut le nombre lui-même.

```rust modifier interface/src/lib.rs
 mod bienvenue;
+mod essai_filtres;
```

```rust modifier interface/src/lib.rs
     let routes = nouveautes::attach(routes);
+    let routes = essai_filtres::attach(routes);
```

```bash serveur
fw serve
```

```bash requete
curl -s http://127.0.0.1:3000/essai-filtres | grep ' = '
```

```text attendu
upper = LE GRAND FLEUVE
lower = le grand fleuve
capitalize = Le grand fleuve
title = Le Grand Fleuve
trim = [bord]
center = [   ici   ]
truncate = le GRAND...
wordcount = 3
join = Aya, Koffi, Aya
unique = Aya Koffi
reject = Aya Aya
assigned_or = aucun surnom, sans sous-titre
pluralize = 0 livres 1 livre 2 livres
count = 0 livre 1 livre 2 livres
filesizeformat = 1.53 MB
fmt = 12.35
urlencode = contes%20%26%20l%C3%A9gendes
linebreaksbr = Une pirogue part.<br/>Elle ne revient pas &#60;seule&#62;.
euros = 12,50 €
entre = *le GRAND fleuve*
```

## Tous les filtres

Pour un texte :

| Filtre | Effet | À savoir |
|---|---|---|
| `upper`, `uppercase` | Tout en majuscules | |
| `lower`, `lowercase` | Tout en minuscules | |
| `capitalize` | Majuscule au début | Le reste passe en **minuscules** |
| `title`, `titlecase` | Majuscule à chaque mot | |
| `trim` | Retire les espaces au bord | |
| `truncate(8)` | Garde 8 lettres, puis `...` | |
| `center(9)` | Centre dans 9 signes | Utile dans un message en texte simple |
| `indent(4)` | Décale les lignes de 4 espaces | |
| `wordcount` | Compte les mots | |
| `linebreaksbr` | Les retours à la ligne deviennent `<br/>` | |
| `linebreaks`, `paragraphbreaks` | Les lignes vides séparent des paragraphes | |
| `urlencode`, `urlencode_strict` | Prépare un texte pour une adresse | Le second transforme aussi `/` |

Pour une liste, un nombre ou une valeur absente :

| Filtre | Effet |
|---|---|
| `join(", ")` | Réunit une liste en un seul texte |
| `unique` | Retire les doublons, dans une boucle `for` |
| `reject("Koffi")` | Retire une valeur, dans une boucle `for` |
| `assigned_or("rien")` | Remplace un texte vide ou une valeur `None` |
| `pluralize("", "s")` | Choisit entre deux fins de mot |
| `filesizeformat` | Écrit une taille de fichier, avec un point décimal |
| `fmt("{:.2}")` | Emploie le format de Rust, ici deux chiffres après le point |

Pour la protection du HTML :

| Filtre | Effet |
|---|---|
| `escape`, `e` | Neutralise le HTML. C'est déjà fait partout, sans l'écrire |
| `safe` | **Retire** la protection. Jamais sur un texte venu d'une personne |

Regardez `linebreaksbr` dans le résultat : il ajoute `<br/>`, mais `<seule>` reste neutralisé. Vous pouvez donc l'employer sur le commentaire d'un visiteur.

Un filtre `json` existe dans Askama, derrière une option que les projets Imbolo n'activent pas. Pour donner du JSON, écrivez une route d'API.

## Présenter un prix, une date ou un résumé

Un filtre ne connaît pas la langue de la page. Pour un prix ou une date, c'est pourtant elle qui décide : « 1 250,00 € » en français, « €1,250.00 » en anglais. Ces présentations se demandent donc à `frame`, qui la connaît.

> **Dans la vie.** Un guide de voyage dit le même prix à tout le monde, mais dans la langue de chacun.

Ajoutons un prix exact, un grand nombre et une date à la page :

```rust modifier interface/src/essai_filtres.rs
 use imbolo_runtime::page::{Frame, Page};
+use imbolo_runtime::time::{Date, Instant};
```

```rust modifier interface/src/essai_filtres.rs
     prix: u32,
+    achat: &'static str,
+    visites: u64,
+    ouverture: Date,
+    maintenant: Instant,
 }
```

```rust modifier interface/src/essai_filtres.rs
-async fn essai(frame: Frame) -> Page<FiltresPage> {
-    Page(FiltresPage {
+async fn essai(frame: Frame) -> Result<Page<FiltresPage>> {
+    Ok(Page(FiltresPage {
         frame,
```

```rust modifier interface/src/essai_filtres.rs
         prix: 1250,
-    })
+        achat: "1250.00",
+        visites: 1_234_567,
+        // Le nombre de jours depuis le 1er janvier 1970.
+        ouverture: Date::from_days(20_638)?,
+        maintenant: Instant::now(),
+    }))
 }
```

```rust modifier interface/src/essai_filtres.rs
 use askama::Template;
+use imbolo_runtime::Result;
 use imbolo_runtime::access::{Access, Routes};
```

```html modifier interface/templates/essai_filtres.html
   <li>euros = {{ prix|euros }}</li>
+  <li>money = {{ frame.money(achat, "€") }}</li>
+  <li>number = {{ frame.number(visites) }}</li>
+  <li>shown = {{ frame.shown(ouverture) }}</li>
+  <li>long_date = {{ frame.long_date(ouverture) }}</li>
+  <li>ago = {{ frame.ago(maintenant) }}</li>
+  <li>excerpt = {{ frame.excerpt(resume, 14) }}</li>
```

```bash serveur
fw serve
```

```bash requete
curl -s http://127.0.0.1:3000/essai-filtres | grep -E 'shown|long_date|ago|excerpt'
```

```text attendu
shown = 04/07/2026
long_date = 4 juillet 2026
ago = à l&#39;instant
excerpt = Une pirogue…
```

<!-- verifier
curl -s http://127.0.0.1:3000/essai-filtres | grep -F "$(printf 'money = 1\342\200\257250,00\302\240€')"
curl -s http://127.0.0.1:3000/essai-filtres | grep -F "$(printf 'number = 1\342\200\257234\342\200\257567')"
-->

| J'écris | Français | Anglais |
|---|---|---|
| `frame.money(prix, "€")` | 1 250,00 € | €1,250.00 |
| `frame.number(total)` | 1 234 567 | 1,234,567 |
| `frame.shown(date)` | 04/07/2026 | 2026-07-04 |
| `frame.long_date(date)` | 4 juillet 2026 | 4 July 2026 |
| `frame.ago(moment)` | il y a 3 jours, dans 2 heures | 3 days ago, in 2 hours |
| `frame.excerpt(texte, 80)` | Un début de texte, puis « … » | Le même |

Trois précisions :

1. `money` ne convertit rien. Il écrit le nombre reçu avec le symbole que vous donnez. Un champ `decimal` lui convient tout de suite.
2. `ago` est calculé quand la page est fabriquée. Une page restée ouverte une heure dit encore « à l'instant ».
3. `excerpt` compte les lettres et coupe entre deux mots, alors que `truncate` coupe où il tombe. Préférez `excerpt` pour un résumé.

L'espace dans « 1 250,00 € » est spéciale : elle empêche le navigateur de couper le prix en deux à la fin d'une ligne.

## Enchaîner

Les filtres se lisent de gauche à droite, comme une chaîne d'usine :

```html
{{ titre|trim|lower|capitalize }}
```

```schema
Trois filtres à la suite
trim : retire les espaces
lower : met en minuscules
capitalize : met la première lettre en majuscule
```

## Le pluriel : deux outils, un piège

Comparez les deux lignes du résultat :

| Outil | Pour zéro |
|---|---|
| `pluralize("", "s")` | « 0 livre**s** », la règle anglaise |
| `frame.count(n, "livre", "livres")` | « 0 livre », la règle de la langue affichée |

En français, zéro est au singulier. Employez donc `frame.count` pour un texte montré aux visiteurs. Il gère aussi les mots irréguliers, comme `frame.count(n, "journal", "journaux")`, et la traduction.

## Écrire le sien

Relisez le module `filters` de `essai_filtres.rs`. Un filtre est une fonction ordinaire, avec trois habitudes :

1. `#[askama::filter_fn]` au-dessus.
2. La valeur en premier, `_: &dyn askama::Values` en deuxième, puis vos options. Un champ de la page arrive avec `&`, sans être copié.
3. Un `askama::Result<String>` en retour.

`{{ prix|euros }}` donne `12,50 €`. `{{ titre|entre("*") }}` montre comment passer une option.

### Lire le filtre `entre`

| Morceau | Ce qu'il fait |
|---|---|
| `mod filters` | Le nom que le gabarit cherche. Un autre nom donne « filtre inconnu » |
| `<T: Display>` | Accepte tout ce qui sait s'afficher : un texte, un nombre, une date |
| `texte: T` | Ce qui est écrit avant la barre |
| `_: &dyn askama::Values` | Des informations données par Askama. Inutiles ici, mais leur place est obligatoire |
| `signe: &str` | Ce qui est écrit entre parenthèses |
| `Ok(format!(…))` | Le nouveau texte. `Ok` dit que tout va bien |

Pour partager un filtre entre plusieurs pages, placez-le dans son propre fichier et écrivez `use crate::filters;` dans chaque page.

## Quand il n'y a pas de filtre

Dans un gabarit, vous pouvez aussi appeler une fonction de Rust :

| Je veux | J'écris |
|---|---|
| Compter une liste | `{{ liste.len() }}` |
| Compter les lettres | `{{ texte.chars().count() }}` |
| Une date dans la langue de la personne | `{{ frame.shown(date) }}` |
| « oui » ou « non » | `{% if actif %}oui{% else %}non{% endif %}` |
| Un mot de remplacement | `{{ nom\|assigned_or("inconnu") }}` |
| Retirer les espaces | `{{ texte.replace(" ", "") }}` |
| Le premier élément | `{% if let Some(x) = liste.first() %}{{ x }}{% endif %}` |

Attention à `texte.len()` : il compte des octets, et « é » en occupe deux.

Avec les [gabarits à la syntaxe de Vue](/notions/gabarits/), la barre `|` est refusée, avec un message clair. Préparez alors la valeur en Rust, comme on le fait dans Vue 3.

## L'erreur classique : ranger la version affichée

« Je mets le nom en majuscules avant de l'enregistrer, ce sera fait. » Un an plus tard, on veut « Aya Mba » sur les cartes. Impossible : la base ne connaît plus que « AYA MBA ».

On range la valeur la plus précise, on la transforme en l'affichant. Une exception : une adresse électronique se range en minuscules, car deux écritures désignent la même personne.

## Exercice : la durée d'un film

Écrivez un filtre `duree` qui reçoit des minutes. `90` donne `1 h 30`, et `45` donne `45 min`. Ajoutez une ligne à la page pour l'essayer avec une boucle sur `[90, 45]`.

<details>
<summary>Voir la solution</summary>

```rust modifier interface/src/essai_filtres.rs
+    /// Durée lisible, à partir des minutes.
+    #[askama::filter_fn]
+    pub fn duree(minutes: &u32, _: &dyn askama::Values) -> askama::Result<String> {
+        Ok(match (minutes / 60, minutes % 60) {
+            (0, minutes) => format!("{minutes} min"),
+            (heures, minutes) => format!("{heures} h {minutes:02}"),
+        })
+    }
+
     /// Place un texte entre deux signes.
```

```html modifier interface/templates/essai_filtres.html
   <li>entre = {{ titre|entre("*") }}</li>
+  <li>duree = {% for minutes in [90, 45] %}{{ minutes|duree }} {% endfor %}</li>
```

`{minutes:02}` écrit toujours deux chiffres : `2 h 05`, et non `2 h 5`.

</details>

<!-- verifier
curl -s http://127.0.0.1:3000/essai-filtres | grep 'duree = 1 h 30 45 min'
-->

```bash execute
cargo fmt --all
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Essayer les filtres"
```

## À retenir

1. `{{ valeur|filtre }}` change l'affichage, jamais la valeur.
2. Les filtres s'enchaînent de gauche à droite.
3. `frame.count` pour un pluriel français.
4. `safe` retire une protection : presque jamais.
