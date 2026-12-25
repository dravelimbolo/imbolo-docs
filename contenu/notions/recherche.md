+++
titre = "Chercher, trier, filtrer, paginer"
resume = "Retrouver un livre parmi des milliers, et ajouter son propre critère à l'API et à la page."
minutes = 35
+++

## Quatre questions différentes

> **Dans la vie.** Vous entrez dans une grande librairie. « Avez-vous un livre qui parle du fleuve ? » : vous **cherchez**. « Seulement ceux en lingala » : vous **filtrez**. « Le moins cher d'abord » : vous **triez**. Et le libraire vous en montre vingt, pas dix mille : il **pagine**.

| Geste | Paramètre | Exemple |
|---|---|---|
| Chercher un texte | `search` | `?search=fleuve` |
| Filtrer sur une valeur | Le nom du champ | `?disponible=true` |
| Trier | `sort` | `?sort=titre`, ou `?sort=-titre` à l'envers |
| Paginer | `page` et `size` | `?page=0&size=20` |

Ce qui suit `?` dans une adresse s'appelle la **chaîne de requête**. `&` sépare deux paramètres. Ils se cumulent.

```schema
Le chemin d'une recherche
L'adresse : ?search=livre&sort=-pages
LivreQuery : lit et contrôle les paramètres
LivreSearch : les critères, en mots du métier
matching : ajoute les conditions à la requête
La base : cherche, trie et rend une page
```

La base fait le travail, jamais Rust. Elle rend vingt lignes, même s'il y en a un million.

## Essayer

Ces exemples emploient la base d'essai de la leçon [Migrations et données d'exemple](/notions/migrations/) :

```bash serveur
FW_DATA_DIR=../essai fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue/livres
curl -s -b ../moi.txt "$A?search=LIVRE%202&sort=-pages&size=2" | grep -o '"titre":"[^"]*"'
curl -s -b ../moi.txt -D - -o /dev/null "$A?disponible=true&size=1" | grep -i total
```

```text attendu
"titre":"Livre 25"
"titre":"Livre 24"
x-total-count: 12
```

`%20` est l'espace, qui n'a pas le droit d'apparaître dans une adresse. La recherche ignore les majuscules.

`x-total-count` donne le nombre d'éléments trouvés, au-delà de la page rendue. C'est lui qui permet d'écrire « page 1 sur 12 ».

## Toutes les règles

| Règle | Détail |
|---|---|
| Champs cherchés | Les champs de texte présents à la création : `text`, `longtext`, `email`, `slug`… |
| Champs triés | `id` et tous les champs, sauf les liens |
| Champs filtrés | Les `bool`, les `choice` et les liens, comme `auteur_id=3` |
| Première page | Elle porte le numéro **0** |
| Taille d'une page | 100 au plus dans l'API, 20 dans les pages |
| Paramètre vide | Il ne compte pas |
| Valeurs absentes | Toujours en dernier, dans les deux sens |
| Égalité | Départagée par `id` : une ligne ne saute pas d'une page à l'autre |

Un ordre inconnu est refusé, pas ignoré :

```bash requete
curl -s -w '\n%{http_code}\n' -b ../moi.txt 'http://127.0.0.1:3000/api/v1/catalogue/livres?sort=couleur'
```

```text attendu
"sort":"ordre inconnu"
422
```

## Dans la page

Ouvrez `http://127.0.0.1:3000/catalogue/pages/livres`. Le formulaire du haut cherche et filtre. Un clic sur un titre de colonne trie, un second clic inverse.

Regardez l'adresse après une recherche : tout y est écrit. On peut donc la garder en favori ou l'envoyer à quelqu'un. C'est pour cela que ce formulaire emploie `method="get"`, et non `post`.

| Dans le gabarit | Rend |
|---|---|
| `list.sorted("titre")` | L'adresse qui trie par titre, ou l'inverse |
| `list.direction("titre")` | Le sens actuel, lu par un lecteur d'écran |
| `list.at(2)` | L'adresse de la troisième page, critères gardés |
| `list.is_filtered()` | Vrai si un critère réduit la liste |

Ce dernier sert à distinguer « aucun livre » de « aucun résultat ». La première phrase invite à ajouter, la seconde à chercher autrement.

## Ajouter son critère : la langue

Le champ `langue` est arrivé après la création des livres : aucun filtre ne le connaît. Ajoutons-le, de l'intérieur vers l'extérieur.

Le critère, dans le métier :

```rust modifier modules/catalogue/src/domain/livre.rs
     pub auteur_id: Option<i64>,
+    /// Langue exacte.
+    pub langue: Option<String>,
 }
```

La condition, dans le stockage :

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
             query.filter(Column::AuteurId.eq(value))
         })
+        .apply_if(search.langue.clone(), |query, value| {
+            query.filter(Column::Langue.eq(value))
+        })
 }
```

`apply_if` ajoute la condition seulement si le critère existe. `matching` sert à la liste **et** au compte : les deux restent d'accord.

Le paramètre, dans l'API :

```rust modifier modules/catalogue/src/adapters/http/livre.rs
     auteur_id: Option<i64>,
+    /// Garde seulement les livres dans cette langue.
+    langue: Option<String>,
 }
```

```rust modifier modules/catalogue/src/adapters/http/livre.rs
             auteur_id: self.auteur_id,
+            langue: self.langue,
         })
```

La page doit garder ce critère quand on trie ou quand on change de page :

```rust modifier modules/catalogue/src/adapters/http/livre_pages.rs
-const FILTERS: &[&str] = &["search", "disponible", "auteur_id"];
+const FILTERS: &[&str] = &["search", "disponible", "auteur_id", "langue"];
```

```html modifier modules/catalogue/templates/livre/liste.html
   {% if !form.value("sort").is_empty() %}<input type="hidden" name="sort" value="{{ form.value("sort") }}">{% endif %}
+  {% call ui::champ(form, "langue", frame.t("Langue"), requis=false) %}{% endcall %}
```

```bash serveur
FW_DATA_DIR=../essai fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue/livres
curl -s -b ../moi.txt -D - -o /dev/null "$A?langue=lingala" | grep -i total
curl -s -b ../moi.txt "$A?langue=lingala&disponible=true&sort=-pages&size=1" | grep -o '"titre":"[^"]*"'
curl -s -b ../moi.txt -D - -o /dev/null "$A?langue=" | grep -i total
```

```text attendu
x-total-count: 8
"titre":"Livre 24"
x-total-count: 25
```

<!-- verifier
curl -sf -b ../moi.txt 'http://127.0.0.1:3000/catalogue/pages/livres?langue=lingala' | grep 'sort=titre' | grep 'langue=lingala'
-->

Un champ laissé vide dans le formulaire donne `langue=`, et ne filtre rien.

## L'erreur classique : tout charger, puis chercher

« Je lis tous les livres, puis je filtre avec Rust. » Avec 25 livres, cela marche. Avec cent mille, chaque visite charge cent mille lignes, et l'application s'arrête faute de mémoire.

> **Dans la vie.** On ne vide pas la bibliothèque sur le trottoir pour trouver un livre.

Autre piège : la recherche au milieu d'un mot ne profite pas d'un index ordinaire, et la base relit la table. C'est invisible jusqu'à des dizaines de milliers de lignes. Au-delà, mesurez, puis pensez à la recherche en texte intégral de votre base.

Avec SQLite, `É` et `é` sont deux lettres différentes pour la recherche.

## Exercice : pas plus de cent pages

Un lecteur pressé veut les livres courts. Écrivez la condition de `pages_max` dans `matching`, puis l'adresse qui montre les livres d'au plus 100 pages, du plus long au plus court.

<details>
<summary>Voir la solution</summary>

```rust
.apply_if(search.pages_max, |query, value| {
    query.filter(Column::Pages.lte(value))
})
```

L'adresse est `/api/v1/catalogue/livres?pages_max=100&sort=-pages`. `lte` veut dire « plus petit ou égal ». Le critère `pages_max: Option<i64>` s'ajoute aussi à `LivreSearch` et à `LivreQuery`, exactement comme la langue.

</details>

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Chercher les livres par langue"
```

## À retenir

1. La base cherche, trie et découpe. Rust reçoit une page.
2. La première page porte le numéro 0.
3. `matching` sert à la liste et au compte.
4. Une recherche vit dans l'adresse : on peut la partager.
