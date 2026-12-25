+++
titre = "Tous les types de champs"
resume = "Adresse électronique, prix, téléphone, texte long, choix, couleur : ranger chaque sorte d'information, même celles que la commande ne connaît pas."
minutes = 45
+++

## Sept types, et tous les autres

> **Dans la vie.** Un artisan a sept outils dans sa caisse. Avec eux, il fabrique un banc, une porte ou un escalier. Il ne demande pas un « outil à escalier ».

`fw generate resource` connaît sept types : `text`, `int`, `bool`, `date`, `datetime`, `file?` et le nom d'une autre ressource. Pour le reste, vous partez du type le plus proche et vous lui ajoutez une règle.

```schema
Fabriquer un type
Le type de départ : text, pour une adresse électronique
La règle : il y a un @, dans domain
La base : pas deux fois la même, avec un index
La page : le bon clavier, avec genre="email"
```

## La table des recettes

| Je veux | Type de départ | Règle à écrire | Dans la page |
|---|---|---|---|
| Une adresse électronique | `text` | Un `@`, en minuscules | `ui::champ`, genre `email` |
| Un téléphone | `text` | Des chiffres, `+` et des espaces | genre `tel` |
| Une adresse de site | `text` | Commence par `https://` | genre `url` |
| Un mot de passe | Aucun : employez les comptes | Déjà écrite | genre `password` |
| Un prix | `int`, en centimes | Au moins zéro | genre `number` |
| Une note, une quantité, un âge | `int` | Entre deux valeurs | genre `number` |
| Un pourcentage | `int` | De 0 à 100 | genre `number` |
| Un texte long | `text`, puis colonne `schema::text` | Une limite plus haute | Une balise `textarea` |
| Une liste fixe : état, taille, niveau | `text` | Fait partie de la liste | Une balise `select` |
| Une liste qui change : catégories | Une ressource et un lien | Déjà écrite | `ui::choix`, créé pour vous |
| Plusieurs valeurs : étiquettes | Une ressource et une table de liaison | Voir [les relations](/notions/relations/) | |
| Une heure seule : ouverture | `text` | La forme `09:30` | genre `time` |
| Une durée | `int`, en minutes | Au moins un | genre `number` |
| Une couleur | `text` | `#` et six signes | genre `color` |
| Un nom d'adresse : `le-fleuve` | `text` | Minuscules, chiffres et tirets, unique | genre `text` |
| Une image, un document | `file?` | Déjà écrite | Créé pour vous |
| Un âge calculé, un total | Aucun champ | Une fonction Rust | `{{ … }}` |

Un nombre à virgule existe aussi : `f64` en Rust, `schema::double` dans la base. Gardez-le pour une mesure, comme une température. **Jamais** pour de l'argent.

Les colonnes `decimal`, `uuid` et `json` de SeaORM ne sont pas activées dans Imbolo. Un `uuid` se range dans un `text`.

## Fabriquons quatre types

La bibliothèque veut un annuaire. Faisons l'essai sur une branche, avec une base à part :

```bash execute
git switch --quiet --create essai-types
fw generate resource Membre nom:text courriel:text categorie:text presentation:text? tarif:int \
  --module annuaire \
  --label categorie=Catégorie --label presentation=Présentation --label tarif='Tarif en centimes'
```

### La règle, dans le métier

```rust modifier modules/annuaire/src/domain/membre.rs
 const MAXIMUM_TEXT_LENGTH: usize = 255;
+const MAXIMUM_PRESENTATION: usize = 2000;
+/// Valeurs acceptées pour la catégorie.
+pub const CATEGORIES: [&str; 3] = ["lecteur", "benevole", "partenaire"];
```

```rust modifier modules/annuaire/src/domain/membre.rs
-            .is_some_and(|text| text.chars().count() > MAXIMUM_TEXT_LENGTH)
+            .is_some_and(|text| text.chars().count() > MAXIMUM_PRESENTATION)
         {
             errors.push((
                 "presentation",
-                format!("{MAXIMUM_TEXT_LENGTH} caractères au maximum"),
+                format!("{MAXIMUM_PRESENTATION} caractères au maximum"),
             ));
         }
+        errors.extend(self.rules());
         errors
     }
+
+    fn rules(&self) -> Vec<(&'static str, String)> {
+        let mut errors = Vec::new();
+        if !is_email(&self.courriel) {
+            errors.push((
+                "courriel",
+                "écrivez une adresse comme nom@exemple.fr".to_owned(),
+            ));
+        }
+        if !CATEGORIES.contains(&self.categorie.as_str()) {
+            errors.push(("categorie", "catégorie inconnue".to_owned()));
+        }
+        if self.tarif < 0 {
+            errors.push(("tarif", "un tarif n'est pas négatif".to_owned()));
+        }
+        errors
+    }
 }
+
+/// Contrôle simple : un nom, `@`, puis un domaine avec un point.
+fn is_email(text: &str) -> bool {
+    text.split_once('@').is_some_and(|(name, domain)| {
+        !name.is_empty() && domain.contains('.') && !text.contains(char::is_whitespace)
+    })
+}
```

Cette règle attrape les fautes de frappe. Elle ne prouve pas que l'adresse existe. Une seule méthode le prouve : envoyer un message avec un lien.

### Une seule façon de l'écrire

`Aya@Exemple.fr` et `aya@exemple.fr` désignent la même personne. On choisit une écriture au moment où la demande arrive :

```rust modifier modules/annuaire/src/adapters/http/membre.rs
         Self {
             nom: request.nom,
-            courriel: request.courriel,
+            courriel: request.courriel.trim().to_lowercase(),
```

L'API et les pages passent toutes les deux par cette conversion.

### La base refuse les doublons

La table n'existe encore nulle part. On peut donc corriger sa création, au lieu d'ajouter une migration :

```rust modifier modules/annuaire/src/adapters/persistence/membre.rs
-            .col(schema::string_null("presentation"))
+            .col(schema::text_null("presentation"))
             .col(schema::big_integer("tarif"));
-        manager.create_table(table).await
+        manager.create_table(table).await?;
+        let mut index = Index::create();
+        index
+            .unique()
+            .name("idx_annuaire_membres_courriel")
+            .table(Alias::new(TABLE))
+            .col(Alias::new("courriel"));
+        manager.create_index(index).await
```

| Colonne | Contient |
|---|---|
| `schema::string` | 255 caractères au plus |
| `schema::text` | Un texte long |

Pourquoi ne pas chercher d'abord si l'adresse existe ? Parce que deux personnes peuvent s'inscrire à la même seconde. Les deux recherches répondent « libre ». Seule la base voit les deux.

> **Dans la vie.** Deux guichets vendent la dernière place du même concert. Il faut une seule liste, tenue par une seule personne.

### La page

Deux lignes changent, et deux composants manquent. Ajoutons-les pour tout le projet :

```html modifier interface/templates/composants.html
+{# Texte sur plusieurs lignes. #}
+{% macro zone(form, nom, libelle, requis=true) %}
+<div class="champ">
+  <label for="{{ nom }}">{{ libelle }}{% if !requis %} <span class="champ-option">{{ frame.t("(facultatif)") }}</span>{% endif %}</label>
+  <textarea id="{{ nom }}" name="{{ nom }}" rows="6"{% if requis %} required{% endif %}
+    {%- if !form.error(nom).is_empty() %} aria-invalid="true" aria-describedby="{{ nom }}-erreur"{% endif %}>{{ form.value(nom) }}</textarea>
+  {% if !form.error(nom).is_empty() %}<p class="champ-erreur message" id="{{ nom }}-erreur">{{ frame.t(form.error(nom)) }}</p>{% endif %}
+</div>
+{% endmacro %}
+
+{# Une valeur parmi une liste fixe de textes. #}
+{% macro liste_fixe(form, nom, libelle, valeurs) %}
+<div class="champ">
+  <label for="{{ nom }}">{{ libelle }}</label>
+  <select id="{{ nom }}" name="{{ nom }}" required
+    {%- if !form.error(nom).is_empty() %} aria-invalid="true" aria-describedby="{{ nom }}-erreur"{% endif %}>
+    <option value="">{{ frame.t("Choisir") }}</option>
+    {% for valeur in valeurs %}
+    <option value="{{ valeur }}"{% if form.value(nom) == valeur %} selected{% endif %}>{{ frame.t(valeur)|capitalize }}</option>
+    {% endfor %}
+  </select>
+  {% if !form.error(nom).is_empty() %}<p class="champ-erreur message" id="{{ nom }}-erreur">{{ frame.t(form.error(nom)) }}</p>{% endif %}
+</div>
+{% endmacro %}
+
 {% macro case(form, nom, libelle) %}
```

```css modifier interface/styles/composants.css
 .champ input:not([type="checkbox"]),
+.champ textarea,
 .champ select {
```

```html modifier modules/annuaire/templates/membre/formulaire.html
-  {% call ui::champ(form, "courriel", frame.t("Courriel")) %}{% endcall %}
-  {% call ui::champ(form, "categorie", frame.t("Catégorie")) %}{% endcall %}
-  {% call ui::champ(form, "presentation", frame.t("Présentation"), requis=false) %}{% endcall %}
+  {% call ui::champ(form, "courriel", frame.t("Courriel"), "email") %}{% endcall %}
+  {% call ui::liste_fixe(form, "categorie", frame.t("Catégorie"), crate::domain::membre::CATEGORIES) %}{% endcall %}
+  {% call ui::zone(form, "presentation", frame.t("Présentation"), requis=false) %}{% endcall %}
```

La liste des catégories n'est écrite qu'une fois, dans `domain`. La règle et la page lisent la même.

## Essayer

```bash execute
cargo fmt --all
mkdir ../types
FW_DATA_DIR=../types fw migrate
```

```bash serveur
FW_DATA_DIR=../types FW_ADMIN_EMAIL=moi@example.org FW_ADMIN_PASSWORD='un-essai-sur-ma-machine' fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1
curl -s -o /dev/null -c ../types.txt $A/auth/connexion -H 'Content-Type: application/json' \
  -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
ajouter() { curl -s -w ' %{http_code}\n' -b ../types.txt $A/annuaire/membres -H 'Content-Type: application/json' -d "$1"; }
ajouter '{"nom":"Aya","courriel":"aya","categorie":"pirate","presentation":null,"tarif":-5}'
ajouter '{"nom":"Aya","courriel":" Aya@Exemple.fr ","categorie":"lecteur","presentation":null,"tarif":1250}'
ajouter '{"nom":"Autre","courriel":"aya@exemple.fr","categorie":"lecteur","presentation":null,"tarif":0}'
```

```text attendu
"categorie":"catégorie inconnue"
"courriel":"écrivez une adresse comme nom@exemple.fr"
"tarif":"un tarif n'est pas négatif"
"courriel":"aya@exemple.fr"
201
cette valeur existe déjà
409
```

La page `http://127.0.0.1:3000/annuaire/pages/membres/ajout` suit les mêmes règles, sans une ligne de plus.

<!-- verifier
P=http://127.0.0.1:3000/annuaire/pages/membres
curl -sf -b ../types.txt $P/ajout > ../types.html
grep 'type="email"' ../types.html
grep '<textarea id="presentation"' ../types.html
grep '<option value="benevole">Benevole' ../types.html
curl -s -b ../types.txt $P -d 'nom=Koffi&courriel=koffi@exemple.fr&categorie=benevole&presentation=Une ligne&tarif=douze' > ../types.html
grep '<option value="benevole" selected' ../types.html
grep '>Une ligne</textarea>' ../types.html
grep 'tarif-erreur' ../types.html
test "$(curl -s -o /dev/null -w '%{http_code}' -b ../types.txt $P -d 'nom=Koffi&courriel=koffi@exemple.fr&categorie=benevole&presentation=Une ligne&tarif=12')" = 303
-->

Les tests créés avec la ressource emploient « Exemple » partout. Vos règles le refusent maintenant : donnez-leur une vraie adresse et une vraie catégorie. C'est bon signe, ils surveillent vraiment.

## Un prix à virgule

Une personne écrit `12,50`, pas `1250`. Deux pièges l'attendent :

| Piège | Pourquoi |
|---|---|
| `genre="number"` refuse `12,50` dans le navigateur | Sans l'attribut `step`, il n'accepte que des entiers |
| `f64` calcule faux | `0.1 + 0.2` donne `0.30000000000000004` |

La solution : un champ texte, et une petite fonction qui en fait des centimes.

```rust
/// `12,50` ou `12.5` devient 1250. Rend `None` si ce n'est pas un prix.
pub fn centimes(text: &str) -> Option<i64> {
    let text = text.trim().replace(',', ".");
    let (euros, reste) = text.split_once('.').unwrap_or((&text, "0"));
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit());
    if !is_number(euros) || !is_number(reste) || reste.len() > 2 {
        return None;
    }
    let reste: i64 = format!("{reste:0<2}").parse().ok()?;
    let euros: i64 = euros.parse().ok()?;
    euros.checked_mul(100)?.checked_add(reste)
}
```

Pour l'affichage, reprenez le filtre `euros` de la leçon sur [les filtres](/notions/filtres/).

## Un nom, toutes ses formes

Vous écrivez un nom une fois. `fw` en tire toutes les écritures dont le projet a besoin :

| Où | Pour `LigneCommande` |
|---|---|
| La commande, une structure Rust | `LigneCommande` |
| Un fichier, une variable | `ligne_commande` |
| Les adresses | `ligne_commandes` |
| La table du module `ventes` | `ventes_ligne_commandes` |
| Un lien vers elle | `ligne_commande_id` |
| À l'écran | Ce que dit `--label` |

Le pluriel est fait en ajoutant un `s`. Le français a d'autres idées : `--plural journaux` corrige `Journal`.

| Nom refusé | Pourquoi |
|---|---|
| `livre` pour une ressource | Il faut une majuscule : `Livre` |
| `Prêt` | Un accent. Écrivez `Pret`, et `--label Pret=Prêt` |
| `id` pour un champ | Il est déjà créé |
| `type`, `match`, `fn` | Ce sont des mots de Rust |

## L'erreur classique : le type trop large

« Je mets `text` partout, je verrai plus tard. » Plus tard, la base contient `12 €`, `12,00`, `douze` et `gratuit`. Aucune somme n'est possible, et personne ne sait corriger dix mille lignes. Une règle coûte trois lignes le premier jour.

## Exercice : le code postal

Un code postal français a cinq chiffres. Quel type de départ choisissez-vous ? Écrivez la règle.

<details>
<summary>Voir la solution</summary>

`text`, et non `int` : `01000` deviendrait `1000`.

```rust
if self.code_postal.len() != 5 || !self.code_postal.bytes().all(|c| c.is_ascii_digit()) {
    errors.push(("code_postal", "cinq chiffres attendus".to_owned()));
}
```

Un nombre sert à calculer. Personne n'additionne des codes postaux.

</details>

L'essai est fini, revenons à la bibliothèque :

```bash execute
git add --all
git commit --quiet --message "Essayer un annuaire"
git switch --quiet -
```

## À retenir

1. Sept types de départ, et une règle pour tous les autres.
2. La règle vit dans `domain`, l'unicité dans la base.
3. L'argent se compte en centimes, dans un `int`.
4. Un numéro que l'on n'additionne pas est un texte.
