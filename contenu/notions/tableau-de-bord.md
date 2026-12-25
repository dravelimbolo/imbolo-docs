+++
titre = "Le tableau de bord"
resume = "Montrer l'essentiel d'un coup d'œil, comprendre d'où viennent les cartes, et fabriquer son propre bilan."
minutes = 35
+++

## L'essentiel, tout de suite

> **Dans la vie.** Le tableau de bord d'une voiture montre la vitesse, l'essence et une lumière rouge si quelque chose ne va pas. Il ne montre pas la liste des pièces du moteur.

`fw add dashboard` a déjà créé celui de la bibliothèque, à l'adresse `/tableau-de-bord`. Une carte par ressource, avec son nombre de fiches et un lien.

```schema
D'où viennent les cartes
fw.toml : la liste des ressources du projet
Le menu et les cartes : sont préparés par fw
Une question par ressource : combien de fiches ?
L'API : vérifie le droit, puis répond
La page : une carte par réponse
```

Une ressource ajoutée demain aura sa carte sans rien écrire.

## Lire le code

Il tient en une fonction, dans `interface/src/dashboard.rs` :

```rust
async fn show(frame: Frame, Overview(resources): Overview) -> Page<Dashboard> {
    Page(Dashboard { frame, resources })
}
```

`Overview` pose les questions et rend une liste de couples :

| Élément | Contient |
|---|---|
| `Entry` | `title`, le titre, `page`, l'adresse des pages, `api`, l'adresse de l'API |
| `Count::Known(12)` | La ressource a répondu : 12 fiches |
| `Count::Unknown` | Elle a répondu, sans donner de total |
| `Count::Unavailable` | Elle est en panne, ou met plus de deux secondes |

Une panne d'un module ne casse donc pas toute la page. Les autres cartes restent là.

## Chacun voit le sien

La page est ouverte à tous, mais une ressource interdite ne donne pas de carte. Comparez :

```bash serveur
FW_DATA_DIR=../essai fw serve
```

```bash requete
compter() { grep -c 'class="carte"' || true; }
echo "sans compte : $(curl -s http://127.0.0.1:3000/tableau-de-bord | compter)"
curl -s -b ../moi.txt http://127.0.0.1:3000/tableau-de-bord | grep -A 6 '<h2>Livres' | grep chiffre
```

```text attendu
sans compte : 0
<strong class="chiffre">25</strong> éléments
```

Personne n'a écrit cette règle dans le tableau de bord. Il pose sa question **avec la session du visiteur**, et l'API répond comme d'habitude. Les droits restent écrits à un seul endroit.

## Fabriquer un bilan

Un total ne suffit pas toujours. La bibliothécaire veut savoir combien de livres sont sortis, et lesquels sont les plus longs. Ces chiffres parlent des livres : la page va donc dans le module `catalogue`, pas dans `interface`.

Le service sait déjà compter avec des critères et trouver les plus longs. On les réunit :

```rust modifier modules/catalogue/src/adapters/http/livre_pages.rs
 use crate::application::livre::LivreService;
-use crate::domain::livre::{Livre, LivreContent};
+use crate::domain::livre::{Livre, LivreContent, LivreSearch};
```

```rust modifier modules/catalogue/src/adapters/http/livre_pages.rs
+/// Quelques chiffres sur les livres.
+#[derive(Template)]
+#[template(path = "livre/bilan.html")]
+struct BilanPage {
+    frame: Frame,
+    total: u64,
+    sortis: u64,
+    longs: Vec<Livre>,
+}
+
+async fn bilan(State(service): Service, frame: Frame) -> Result<Page<BilanPage>> {
+    let sortis = LivreSearch {
+        disponible: Some(false),
+        ..LivreSearch::default()
+    };
+    Ok(Page(BilanPage {
+        frame,
+        total: service.count(&LivreSearch::default()).await?,
+        sortis: service.count(&sortis).await?,
+        longs: service.plus_longs(3).await?,
+    }))
+}
+
 /// Sert à la création, sans identifiant, et à la modification.
```

```rust modifier modules/catalogue/src/adapters/http/livre_pages.rs
         .page("/ajout", CREATE, create_page)
+        .page("/bilan", UPDATE, bilan)
```

### Lire ce code

| Morceau | Ce qu'il fait |
|---|---|
| `#[derive(Template)]` | Transforme la structure en page |
| `struct BilanPage` | Les quatre valeurs que le gabarit pourra afficher |
| `State(service)` | Reçoit le service des livres |
| `frame: Frame` | Reçoit le décor : la langue, le menu, la personne |
| `disponible: Some(false)` | Le critère : seulement les livres sortis |
| `..LivreSearch::default()` | Laisse vides tous les autres critères |
| `service.count(…).await?` | Demande un nombre à la base. `?` montre la page d'erreur si elle ne répond pas |
| `.page("/bilan", UPDATE, bilan)` | Une adresse, un droit, une fonction |

`UPDATE` demande le droit de modifier les livres : le bilan est réservé au personnel.

```html fichier modules/catalogue/templates/livre/bilan.html
{% extends "gabarits/page.html" %}
{% import "composants.html" as ui %}

{% block titre %}{{ frame.t("Bilan des livres") }}{% endblock %}

{% block contenu %}
<h1>{{ frame.t("Bilan des livres") }}</h1>
<div class="cartes">
  {% call ui::carte(frame.t("En rayon")) %}
  <p><strong class="chiffre">{{ total - sortis }}</strong></p>
  {% endcall %}
  {% call ui::carte(frame.t("Sortis")) %}
  <p><strong class="chiffre">{{ sortis }}</strong> {{ frame.t("sur") }} {{ total }}</p>
  <p><progress value="{{ sortis }}" max="{{ total }}">{{ sortis }} / {{ total }}</progress></p>
  {% endcall %}
</div>
{% call ui::tableau(frame.t("Les plus longs en rayon")) %}
  <thead><tr><th scope="col">{{ frame.t("Titre") }}</th><th scope="col">{{ frame.t("Pages") }}</th></tr></thead>
  <tbody>
    {% for livre in longs %}
    <tr><td><a href="/catalogue/pages/livres/{{ livre.id }}">{{ livre.content.titre }}</a></td><td>{{ livre.content.pages }}</td></tr>
    {% endfor %}
  </tbody>
{% endcall %}
{% endblock %}
```

| Morceau du gabarit | Ce qu'il fait |
|---|---|
| `{% extends "gabarits/page.html" %}` | Reprend l'en-tête, le menu et le pied de page |
| `{% import "composants.html" as ui %}` | Apporte les composants sous le petit nom `ui` |
| `{% call ui::carte(…) %}` | Ouvre une carte. Ce qui suit va dedans, jusqu'à `{% endcall %}` |
| `{{ total - sortis }}` | Un petit calcul, permis dans un gabarit |
| `{% for livre in longs %}` | Une ligne du tableau par livre |
| `frame.t("…")` | Traduit la phrase dans la langue de la personne |

Un lien depuis le tableau de bord, montré seulement au personnel :

```html modifier interface/templates/tableau_de_bord.html
 <h1>{{ frame.t("Tableau de bord") }}</h1>
+{% if frame.has_role("admin") %}<p><a href="/catalogue/pages/livres/bilan">{{ frame.t("Bilan des livres") }}</a></p>{% endif %}
```

```bash serveur
FW_DATA_DIR=../essai fw serve
```

```bash requete
B=http://127.0.0.1:3000/catalogue/pages/livres/bilan
curl -s -o /dev/null -w 'sans compte : %{http_code}\n' $B
curl -s -b ../moi.txt $B | grep -E 'chiffre|<progress'
```

```text attendu
sans compte : 401
<strong class="chiffre">12</strong>
<strong class="chiffre">13</strong> sur 25
<progress value="13" max="25">
```

<!-- verifier
curl -s -b ../moi.txt http://127.0.0.1:3000/tableau-de-bord | grep 'livres/bilan'
! curl -s http://127.0.0.1:3000/tableau-de-bord | grep 'livres/bilan'
-->

`<progress>` est une barre dessinée par le navigateur. Aucun script, aucune bibliothèque.

## Choisir ses chiffres

| Question à se poser | Mauvais chiffre | Bon chiffre |
|---|---|---|
| Que vais-je faire en le voyant ? | 25 livres au total | 3 retards à relancer |
| Est-il comparable ? | 13 sortis | 13 sortis sur 25 |
| Est-il encore vrai ? | Un total calculé hier, sans le dire | Un total avec sa date |

Un chiffre long à calculer se garde quelques minutes : voir [le cache](/notions/cache/).

## Ce qu'Imbolo ne fournit pas

Aucune bibliothèque de graphiques n'est incluse. Pour des courbes, deux chemins :

1. Une image `svg` écrite dans un gabarit, si la courbe est simple.
2. Un [client React, Vue ou Angular](/notions/clients/) avec la bibliothèque de votre choix.

Il n'y a pas de site d'administration séparé. Chaque ressource a ses propres pages, avec liste, recherche, ajout, modification et suppression. Le tableau de bord les réunit.

## L'erreur classique : tout compter en Rust

```rust
let livres = service.list(&LivreSearch::default(), 0, 100).await?;
let sortis = livres.iter().filter(|livre| !livre.content.disponible).count();
```

Avec 25 livres, le résultat est juste. Avec 300, il est **faux** : la liste s'arrête à 100. `service.count` pose la question à la base, qui compte tout sans rien transporter.

## Exercice : les auteurs

Ajoutez au bilan le nombre de livres du premier auteur, celui qui a le numéro 1. Quel critère employez-vous ?

<details>
<summary>Voir la solution</summary>

```rust
let premier = LivreSearch {
    auteur_id: Some(1),
    ..LivreSearch::default()
};
let livres = service.count(&premier).await?;
```

Le nombre s'ajoute ensuite à `BilanPage`, puis au gabarit. `..LivreSearch::default()` veut dire « et rien d'autre » : tous les autres critères restent vides.

</details>

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Ajouter le bilan des livres"
```

## À retenir

1. Une ressource, une carte, sans rien écrire.
2. Le tableau de bord ne connaît aucun droit : il demande à l'API.
3. Un bilan sur un sujet va dans le module de ce sujet.
4. C'est la base qui compte.
