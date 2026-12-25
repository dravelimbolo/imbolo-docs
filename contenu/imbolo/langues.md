+++
titre = "Proposer plusieurs langues"
resume = "Traduire les pages, choisir la bonne langue pour chaque personne et retrouver les textes oubliés."
minutes = 35
+++

## Le menu en deux langues

> **Dans la vie.** Un restaurant près d'une gare a deux menus. Les plats sont les mêmes, seuls les mots changent. La personne qui sert regarde le client et tend le bon menu.

Une seule ligne déclare vos langues. La première sert par défaut :

```toml modifier fw.toml
 schema = 1
+langues = ["fr", "en"]
```

```bash execute
fw generate wiring
```

## Comment la langue est choisie

```schema
Quelle langue pour cette personne ?
Son compte : elle a choisi une langue dans ses préférences
Son navigateur : il annonce les langues qu'elle lit
Le projet : à défaut, la première langue déclarée
```

Personne ne doit chercher un petit drapeau dans un coin : la bonne langue arrive le plus souvent toute seule.

## La phrase française est la clé

Dans beaucoup d'outils, on écrit `accueil.titre.principal` dans la page, et la vraie phrase ailleurs. Ici, on garde la phrase française dans la page. Elle sert à retrouver sa traduction :

```html modifier interface/templates/accueil.html
-<h1>Bienvenue dans ma boutique</h1>
-<p>Des objets choisis un par un, préparés à la main.</p>
+<h1>{{ frame.t("Bienvenue dans ma boutique") }}</h1>
+<p>{{ frame.t("Des objets choisis un par un, préparés à la main.") }}</p>
```

`frame.t` veut dire : « cette phrase, dans la langue de la personne ».

Les traductions communes vont dans un fichier par langue, à la racine :

```toml fichier traductions/en.toml
"Bienvenue dans ma boutique" = "Welcome to my shop"
"Des objets choisis un par un, préparés à la main." = "Objects chosen one by one, prepared by hand."
```

```bash execute
fw generate wiring
```

Demandons la page comme le ferait un navigateur anglais, puis français :

```bash requete
curl -s http://127.0.0.1:3000/ -H 'Accept-Language: en' | grep '<h1>'
curl -s http://127.0.0.1:3000/ -H 'Accept-Language: fr' | grep '<h1>'
```

```text attendu
Welcome to my shop
Bienvenue dans ma boutique
```

Une phrase sans traduction reste en français. La page n'affiche jamais un code bizarre.

## Retrouver les oublis

Relire toutes les pages à la main est long. `fw check` le fait :

```bash
fw check --only traductions
```

Il cite chaque texte sans traduction, avec son fichier et sa ligne :

```text
modules/catalogue/templates/produit/formulaire.html:11 : « Prix » n'est pas traduit
dans modules/catalogue/traductions/en.toml
```

<!-- verifier
! fw check --only traductions > ../oublis.txt 2>&1
grep -F '« Prix » n'"'"'est pas traduit dans modules/catalogue/traductions/en.toml' ../oublis.txt
-->

Les textes d'un module se traduisent dans le module. Ils le suivront s'il part dans un autre projet :

```toml fichier modules/catalogue/traductions/en.toml
"Produit" = "Product"
"Produits" = "Products"
"Nom" = "Name"
"Prix" = "Price"
"Actif" = "Active"
"Note" = "Note"
"doit être supérieur à zéro" = "must be greater than zero"
```

```toml fichier modules/vitrine/traductions/en.toml
"Affiche" = "Poster"
"Affiches" = "Posters"
"Titre" = "Title"
"Image" = "Image"
"choisir une image" = "choose an image"
```

Les messages d'Imbolo, comme « Ajouter un élément » ou « est obligatoire », sont déjà traduits en anglais. Les écrans React lisent les mêmes fichiers, copiés par `fw generate wiring`.

> Ce contrôle voit seulement les textes placés dans `frame.t`. Un texte écrit directement dans une page, comme « Voir les horaires », lui échappe : il faut d'abord l'entourer.

## Une phrase avec une valeur

Ne collez jamais des morceaux de phrase : l'ordre des mots change d'une langue à l'autre. Donnez un nom à la valeur, entre accolades :

```toml
"il reste {nombre} places" = "{nombre} seats left"
```

> **Dans la vie.** Une phrase est une étagère, pas un train. En anglais, la case « nombre » est à un autre endroit, mais elle porte la même étiquette.

Pour accorder un nom, il y a `frame.count(total, "produit", "produits")`. En français, zéro est au singulier ; en anglais, au pluriel. Il le sait.

Une donnée enregistrée, comme le nom d'un produit, ne se traduit pas ainsi : affichez-la telle quelle.

## Exercice : traduire les horaires

Traduisez le titre et les deux colonnes de la page `/horaires`.

1. Entourez « Horaires », « Jour » et « Ouverture » avec `frame.t`.
2. Ajoutez les trois traductions dans `traductions/en.toml`.
3. Lancez `fw generate wiring`, puis demandez la page en anglais.

<details>
<summary>Voir la solution</summary>

```html modifier interface/templates/horaires.html
-<h1>Horaires</h1>
+<h1>{{ frame.t("Horaires") }}</h1>
```

```html modifier interface/templates/horaires.html
-    <tr><th scope="col">Jour</th><th scope="col">Ouverture</th></tr>
+    <tr><th scope="col">{{ frame.t("Jour") }}</th><th scope="col">{{ frame.t("Ouverture") }}</th></tr>
```

```toml modifier traductions/en.toml
 "Bienvenue dans ma boutique" = "Welcome to my shop"
+"Horaires" = "Opening hours"
+"Jour" = "Day"
+"Ouverture" = "Open"
```

</details>

```bash execute
fw generate wiring
```

<!-- verifier
curl -sf http://127.0.0.1:3000/horaires -H 'Accept-Language: en' | grep -F '<h1>Opening hours</h1>'
-->

Avec plusieurs langues, chaque compte peut choisir la sienne : l'API a donc changé, et le client doit le savoir.

```bash execute
fw generate client
fw check --skip audit
git add --all
git commit --quiet --message "Parler anglais"
```

## À retenir

1. La phrase française dans `frame.t` sert de clé.
2. La langue vient du compte, puis du navigateur.
3. `fw check` cite les textes oubliés, avec leur ligne.
4. Une phrase se traduit entière, avec des valeurs nommées.
