+++
titre = "Composants, styles et thèmes"
resume = "Assembler une page avec des pièces prêtes, changer toute l'apparence, puis fabriquer sa propre pièce."
minutes = 25
+++

## Des pièces prêtes à poser

> **Dans la vie.** Pour monter une cuisine, on ne fabrique pas les poignées. On choisit des éléments qui vont ensemble, et l'on se concentre sur la disposition.

Un **composant** est un morceau de page déjà dessiné : bouton, champ, tableau. Ils sont dans `interface/templates/composants.html`, et ils vous appartiennent.

```schema
Du composant à la page
Le composant : le HTML juste, écrit une fois
Les styles : l'apparence, dans composants.css
Les tokens : les couleurs et les espaces, dans tokens.css
```

## Une page de démonstration

```html fichier interface/templates/vitrine.html
{% extends "gabarits/page.html" %}
{% import "composants.html" as ui %}

{% block titre %}Vitrine{% endblock %}

{% block contenu %}
<h1>Vitrine</h1>
{% call ui::alerte("succes", "Votre livre est réservé.") %}{% endcall %}
{% call ui::alerte("erreur", "Ce livre est déjà prêté.") %}{% endcall %}

{% call ui::carte("Horaires") %}
<p>Ouvert du mardi au samedi.</p>
{% endcall %}

{% call ui::tableau("Livres prêtés") %}
  <thead><tr><th scope="col">Livre</th><th scope="col">Retour</th></tr></thead>
  <tbody><tr><td>Le fleuve</td><td>Mardi</td></tr></tbody>
{% endcall %}

{% call ui::etat_vide("Aucune réservation", "Vos réservations apparaîtront ici.") %}
  {% call ui::lien_bouton("/nouveautes", "Voir les nouveautés", "secondaire") %}{% endcall %}
{% endcall %}

<div class="actions">
  {% call ui::lien_bouton("/hall", "Entrer") %}{% endcall %}
  {% call ui::lien_bouton("/hall", "Plus tard", "discret") %}{% endcall %}
</div>
{% endblock %}
```

```rust modifier interface/src/salles.rs
         .page("/hall", Access::Public, hall)
+        .page("/vitrine", Access::Public, vitrine)
```

```rust modifier interface/src/salles.rs
+#[derive(Template)]
+#[template(path = "vitrine.html")]
+struct VitrinePage {
+    frame: Frame,
+}
+
+async fn vitrine(frame: Frame) -> Page<VitrinePage> {
+    Page(VitrinePage { frame })
+}
+
 fn salle(frame: Frame, nom: &str, texte: String) -> Page<SallePage> {
```

```bash serveur
fw serve
```

Ouvrez `http://127.0.0.1:3000/vitrine`.

<!-- verifier
curl -sf http://127.0.0.1:3000/vitrine | grep -F 'Votre livre est réservé.'
curl -sf http://127.0.0.1:3000/vitrine | grep -F 'Aucune réservation'
-->

### Lire un appel

```html
{% call ui::lien_bouton("/hall", "Plus tard", "discret") %}{% endcall %}
```

| Morceau | Sens |
|---|---|
| `{% import "composants.html" as ui %}` | En haut de la page : « j'emploie cette boîte, et je l'appelle `ui` » |
| `call ui::lien_bouton` | Pose le composant `lien_bouton` de la boîte `ui` |
| `"/hall"`, `"Plus tard"` | Les réglages, **dans l'ordre** : l'adresse, puis le texte |
| `"discret"` | Un réglage facultatif. Sans lui, le bouton est `principal` |
| `{% endcall %}` | La fin, toujours obligatoire |

Certains composants entourent un contenu. Pour `carte`, ce que vous écrivez entre `call` et `endcall` va **dans** la carte. Pour un bouton, il n'y a rien à mettre : les deux se suivent.

Pour connaître les réglages d'un composant, ouvrez `composants.html` et cherchez `macro carte`. La première ligne les montre tous.

## Tous les composants

| Composant | Il sert à | Exemple |
|---|---|---|
| `bouton` | Envoyer un formulaire | `ui::bouton("Enregistrer")` |
| `lien_bouton` | Ouvrir une page | `ui::lien_bouton("/hall", "Entrer")` |
| `champ` | Saisir un texte, un nombre, une date | `ui::champ(form, "titre", "Titre")` |
| `zone` | Saisir plusieurs lignes | `ui::zone(form, "resume", "Résumé")` |
| `case` | Cocher | `ui::case(form, "urgent", "Urgent")` |
| `oui_non` | Répondre oui, non ou rien | `ui::oui_non(form, "relie", "Relié")` |
| `choix` | Choisir dans une liste | `ui::choix(form, "rayon", "Rayon", rayons)` |
| `liste_deroulante` | Choisir parmi des valeurs fixes | `ui::liste_deroulante(form, "etat", "État", ["neuf", "bon"])` |
| `cases` | Cocher plusieurs éléments liés | `ui::cases(form, "livres_ids", "Livres", livres)` |
| `recherche` | Chercher dans une liste | `ui::recherche(form, "Texte à chercher")` |
| `fichier` | Choisir un fichier | `ui::fichier("couverture", "Couverture")` |
| `apercu` | Montrer une image envoyée | `ui::apercu(adresse, "Couverture")` |
| `identifiant` | Aider le gestionnaire de mots de passe | `ui::identifiant(adresse)` |
| `carte` | Grouper des informations | `ui::carte("Horaires")` |
| `tableau` | Montrer une liste en colonnes | `ui::tableau("Livres prêtés")` |
| `alerte` | Confirmer, ou signaler un problème | `ui::alerte("succes", "C'est fait")` |
| `etat_vide` | Accueillir quand il n'y a rien | `ui::etat_vide("Aucun livre", "…")` |
| `icone` | Poser un petit dessin à côté d'un texte | `ui::icone("calendar")` |
| `image` | Montrer l'image d'un élément, ou un dessin si elle manque | `ui::image(adresse)` |
| `pagination` | Passer d'une page de liste à l'autre | `ui::pagination(span)` |

Les champs de saisie ont leur propre leçon, [Les formulaires](/notions/formulaires/).

Un bouton a quatre genres. Un seul bouton `principal` par page : si tout crie, rien ne s'entend.

| Genre | Pour |
|---|---|
| `principal` | L'action la plus utile de la page |
| `secondaire` | Les autres actions |
| `danger` | Ce qui détruit |
| `discret` | Ce que peu de gens cherchent |

## Les écrans que fw dessine

Quand vous créez une ressource, `fw` choisit la présentation de sa liste d'après ses champs :

| Votre ressource | Sa liste |
|---|---|
| Elle a une image ou un fichier | Une galerie : l'image, puis le nom |
| Elle a un nom, et presque rien d'autre | Des tuiles avec un dessin, comme des rayons |
| Tout le reste | Un tableau |

> **Dans la vie.** Un libraire pose les beaux livres de face, pour montrer la couverture. Il range les romans de dos. Et il écrit les nouveautés sur une ardoise. Même magasin, trois façons de montrer.

Un clic ouvre la **fiche** : une page qui montre tout l'élément, avec les boutons pour le modifier. Les dessins viennent du nom : « Livres » donne un livre, « Séances » un calendrier. Si le dessin ne convient pas, choisissez-en un autre avec la constante `ICON`, en haut du fichier de pages de la ressource.

## Changer l'apparence

Trois niveaux, du plus rapide au plus précis :

1. **Le thème.** `fw theme registre` change tout d'un coup.
2. **Les tokens.** Une couleur, un espace, un arrondi, dans `interface/styles/tokens.css`.
3. **Le composant.** Sa forme même, dans `composants.html` et `composants.css`.

| Thème | Apparence |
|---|---|
| `riviere` | Le vert d'Imbolo, sombre pour tous. Celui d'un projet neuf |
| `neutre` | Gris et simple, à personnaliser |
| `registre` | Grands textes et bandeau foncé |
| `galet` | Arrondi, pour le grand public |
| `bootstrap` | Bootstrap 5 |
| `material` | Le style Material |
| `tailwind` | Les classes de Tailwind, dans un client séparé |

```bash execute
fw theme
fw theme registre
fw theme riviere
```

```text attendu
riviere
```

Un **token** est une couleur qui porte le nom de son rôle : `--couleur-action`, et non « bleu ». Le jour où l'action devient verte, une ligne suffit.

Le thème `riviere` a une seule palette, sombre. Les autres en ont deux : la première est claire, la seconde sert quand l'appareil est réglé en sombre.

## L'erreur classique : une couleur illisible

Du vert foncé sur du vert plus foncé est élégant, et personne ne peut le lire au soleil. Un test du projet calcule la différence entre le texte et son fond. Essayons :

```bash execute
cp interface/styles/tokens.css ../tokens.css
sed -i 's/--couleur-texte: #ecf5f0;/--couleur-texte: #29443c;/' interface/styles/tokens.css
cargo test --quiet -p interface > ../refus.txt 2>&1 && exit 1 || grep 'minimum' ../refus.txt
cp ../tokens.css interface/styles/tokens.css
```

```text attendu
texte sur fond
minimum 4.5
```

## Exercice : fabriquer une étiquette

Créez un composant `etiquette(texte)` qui affiche un petit mot dans un cadre, puis employez-le dans la vitrine.

<details>
<summary>Voir la solution</summary>

Un composant est une `macro`, à placer dans `composants.html` :

```html modifier interface/templates/composants.html
+{# Petit mot encadré, comme « Nouveau ». #}
+{% macro etiquette(texte) %}
+<span class="etiquette">{{ texte }}</span>
+{% endmacro %}
+
 {# Le contenu se place entre call et endcall. #}
```

```css modifier interface/styles/composants.css
+.etiquette {
+  display: inline-block;
+  padding: var(--espace-1) var(--espace-2);
+  border: 1px solid var(--couleur-bordure);
+  border-radius: var(--arrondi);
+  font-size: var(--texte-petit);
+}
+
 .alerte {
```

```html modifier interface/templates/vitrine.html
-<h1>Vitrine</h1>
+<h1>Vitrine {% call ui::etiquette("Nouveau") %}{% endcall %}</h1>
```

Il emploie les tokens. Il suivra donc le thème et le mode sombre sans rien faire de plus.

</details>

<!-- verifier
curl -sf http://127.0.0.1:3000/vitrine | grep -F '<span class="etiquette">Nouveau</span>'
curl -sf http://127.0.0.1:3000/styles.css | grep -F '.etiquette {'
-->

```bash execute
cargo fmt --all
git add --all
git commit --quiet --message "Ajouter la vitrine"
```

## À retenir

1. Un composant se pose, un token se règle, un thème change tout.
2. Un seul bouton principal par page.
3. Un composant à vous est une macro qui emploie les tokens.
