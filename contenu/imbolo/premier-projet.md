+++
titre = "Créer son premier projet"
resume = "Installer Imbolo, lancer une vraie application et modifier sa première page."
minutes = 25
+++

## Un framework, c'est une maison déjà raccordée

Une application web doit répondre aux navigateurs, protéger les formulaires, parler à une base de données. Tout écrire soi-même prend des mois.

> **Dans la vie.** Vous pouvez construire une maison en fabriquant vos briques et vos tuyaux. Ou choisir un plan éprouvé, avec l'eau et l'électricité raccordées, puis décorer et ajouter des pièces. Un **framework** est cette maison raccordée. Vous restez propriétaire : tout le code créé est dans votre dossier.

Imbolo ajoute une idée : la maison peut grandir. On commence avec un seul bâtiment, et on pourra en sortir une pièce plus tard sans tout démolir.

```schema
Ce qui se passe quand vous ouvrez une page
Le navigateur : demande une adresse
Votre application : trouve la page qui correspond
La page : est remplie avec les bonnes valeurs
Le navigateur : l'affiche
```

Il vaut mieux avoir lu [Écrire un premier programme](/rust/premier-programme/) avant de continuer.

## Installer la commande fw

@inclure installer

Vérifiez que la commande répond :

```bash execute
fw --version
```

## Créer le projet

```bash execute
fw new ma-boutique --no-input
cd ma-boutique
```

`fw new` crée le dossier `ma-boutique`. `--no-input` prend les choix conseillés, sans poser de question : des pages web, des comptes et un espace d'administration. Vous les découvrirez dans les prochaines leçons.

Préparez la base de données, puis lancez l'application :

```bash execute
fw migrate
```

```bash serveur
fw serve
```

La première fois, Rust compile toutes les pièces : comptez quelques minutes. Ouvrez ensuite `http://127.0.0.1:3000` dans votre navigateur.

> `127.0.0.1` veut dire « mon propre ordinateur ». `3000` est le numéro de la porte où l'application écoute. Personne d'autre ne peut la voir.

La page de bienvenue montre le nom du projet, ses choix et les prochaines commandes. Pour arrêter l'application, revenez dans le terminal et appuyez sur Ctrl+C.

## Visiter la maison

| Dossier ou fichier | Son rôle | Dans la maison |
|---|---|---|
| `fw.toml` | Les choix du projet | Le plan de l'architecte |
| `interface` | Les pages et les styles | La décoration |
| `modules` | Votre métier, un dossier par sujet | Les pièces |
| `generated` | Le branchement des modules, écrit par `fw` | Les tuyaux dans les murs |
| `app` | Le démarrage de l'application | L'interrupteur général |

Une seule règle à retenir : ne modifiez pas `generated`. `fw` réécrit ce dossier quand le projet change. Tout le reste est à vous.

`modules` contient déjà `auth`, le module des comptes. Vos sujets viendront à côté. Les autres dossiers serviront plus tard, vous pouvez les ignorer aujourd'hui.

## Modifier la page

Ouvrez `interface/templates/accueil.html`. C'est du HTML, avec des parties entre doubles accolades. Elles sont remplacées au moment d'afficher la page :

```html
<p>{{ frame.t("Votre application") }} <strong>{{ project.name }}</strong></p>
```

> **Dans la vie.** Une carte d'invitation imprimée porte « Cher ……… ». On la remplit pour chaque invité. Un **gabarit** est cette carte : le texte fixe est écrit une fois, les trous sont remplis à chaque affichage.

Laissez `fw serve` ouvert pendant que vous travaillez : il relance l'application après chaque fichier enregistré.

## Exercice : votre propre titre

Remplacez le grand titre « Bienvenue dans Imbolo » par « Bienvenue dans ma boutique ».

1. Cherchez la balise `<h1>` dans `interface/templates/accueil.html`.
2. Remplacez toute la ligne par votre titre.
3. Enregistrez, attendez la fin de la compilation et rechargez la page.

<details>
<summary>Voir la solution</summary>

```html modifier interface/templates/accueil.html
-      <h1>{{ frame.t("Bienvenue dans") }} <span>Imbolo</span></h1>
+      <h1>Bienvenue dans <span>ma boutique</span></h1>
```

<!-- verifier
curl -sf http://127.0.0.1:3000/ | grep -F '<h1>Bienvenue dans <span>ma boutique</span></h1>'
-->

La ligne marquée `-` est à retirer, la ligne marquée `+` est à écrire, sans le signe. Toutes les leçons montrent les changements ainsi.

Le mot `span` garde la couleur verte de la seconde partie. Sans lui, le titre fonctionne aussi.

</details>

## Vérifier son projet

Avant d'aller plus loin, demandez à `fw` de relire votre travail :

```bash execute
fw check --skip audit
```

Il contrôle la mise en forme, l'organisation du code et lance les tests. Prenez l'habitude de le lancer avant chaque sauvegarde importante.

`--skip audit` saute un dernier contrôle, qui cherche des failles connues dans les bibliothèques utilisées. Il demande un outil de plus. Installez-le quand vous voudrez publier votre application, puis lancez `fw check` tout court :

```bash
cargo install --locked cargo-deny
```

## À retenir

1. `fw new` crée un projet complet dont vous possédez le code.
2. `fw serve` lance l'application et la relance à chaque modification.
3. Les pages sont dans `interface/templates`.
4. On ne modifie jamais `generated`.
