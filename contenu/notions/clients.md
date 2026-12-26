+++
titre = "Les clients React, Vue et Angular"
resume = "Comprendre ce que contient un client séparé, et lire le même écran dans les trois frameworks."
minutes = 40
+++

## Qui dessine l'écran ?

> **Dans la vie.** Un meuble peut arriver monté, ou en pièces avec une notice. Monté, il est prêt tout de suite. En pièces, vous l'assemblez chez vous, et vous pouvez changer les étagères de place sans rappeler le magasin.

| Pages du serveur | Client séparé |
|---|---|
| Rust envoie la page finie | Rust envoie des données |
| Marche sans JavaScript | A besoin de JavaScript |
| Un seul projet à entretenir | Deux projets, deux langages |
| Parfait pour des formulaires et des listes | Parfait pour un écran très vivant : carte, dessin, discussion |

React, Vue et Angular font le même métier. Choisissez celui que votre équipe connaît. Les pages du serveur restent en place : les deux peuvent vivre ensemble.

| | React | Vue | Angular |
|---|---|---|---|
| Un écran est | Une fonction qui rend du JSX | Un fichier `.vue` | Une classe et son gabarit |
| Une valeur qui change | `useState` | `ref` | `signal` |
| Style de travail | Libre, on assemble | Guidé, proche du HTML | Tout est prévu, plus de règles |

## Essayer sans s'engager

Prenons Vue, sur une branche que nous jetterons à la fin. Il faut [Node](https://nodejs.org/fr) 22.23, 24.15, 26 ou plus récent.

```bash execute
git switch --quiet --create essai-vue
fw add vue
npm ci --prefix client --no-fund
fw generate client
```

```text attendu
client/openapi.json mis à jour
```

Tous les écrans de la bibliothèque existent déjà : auteurs, livres, séances, connexion. Ils ont le même aspect que les pages du serveur.

En développement, deux programmes tournent ensemble. `fw serve` dans un terminal, et dans un autre :

```bash
npm run dev --prefix client
```

Ouvrez alors `http://localhost:5173/app/`. Si `fw serve` emploie un autre port, donnez-le au client : `FW_API_URL=http://127.0.0.1:3001` devant `npm run dev`.

## Ce que contient `client`

| Dossier | Contient | À vous ? |
|---|---|---|
| `openapi.json` | L'accord avec Rust | Écrit par `fw`, gardé dans Git |
| `src/api/generated` | Les fonctions d'appel et leurs types | Écrit à chaque fois, absent de Git |
| `src/api` | Erreurs, session, lecture des formulaires | Oui |
| `src/app` | Cadre, menu, droits | Oui |
| `src/pages` | Un dossier par ressource | Oui |
| `src/ui` | Boutons, champs, tableaux | Oui |

Et dans le dossier d'une ressource :

| Fichier | Rôle |
|---|---|
| `data.ts` | Parle à l'API et lit le formulaire. Le même dans les trois frameworks |
| `queries.ts` | Garde les réponses un moment, pour ne pas redemander |
| `Liste`, `Fiche`, `Formulaire`, `Suppression` | Les écrans |
| `routes.ts` | Les adresses et le titre dans le menu |
| `ecrans.test.ts` | Les tests, sans serveur |

## Le même champ, trois écritures

Voici « Titre » dans le formulaire d'un livre.

React :

```tsx
<Champ nom="titre" libelle={t("Titre")} valeur={item.titre} erreur={erreurs.titre} />
```

Vue :

```html
<Champ nom="titre" :libelle="t('Titre')" :valeur="item?.titre" :erreur="erreurs.titre" />
```

Angular :

```html
<app-champ nom="titre" [libelle]="t('Titre')" [valeur]="item?.titre" [erreur]="erreurs().titre" />
```

Les noms ne changent pas. Qui sait lire l'un sait presque lire les autres, et passe sans peine aux composants des pages du serveur.

| Composant | Pour |
|---|---|
| `Champ`, `Case`, `Choix`, `OuiNon`, `Fichier` | Saisir |
| `Bouton`, `LienBouton` | Agir, ou aller ailleurs |
| `Tableau`, `Carte`, `Apercu`, `Vignette`, `Icone` | Montrer |
| `Pagination` | Passer d'une page de liste à l'autre |
| `Alerte`, `EtatVide` | Expliquer ce qui se passe |

## L'accord avec Rust

```schema
Un changement qui ne passe pas inaperçu
Rust : un champ change de nom
fw generate client : le nouvel accord est écrit
TypeScript : chaque écran qui employait l'ancien nom est montré
Vous : corrigez, puis relancez les contrôles
```

```bash execute
npm run check --prefix client
```

```text attendu
passed
```

Cette commande vérifie les types, le style et les tests du client. `fw check` la lance aussi, et refuse un `openapi.json` en retard.

Tentons l'erreur, pour la voir. Un écran demande un champ qui n'existe pas :

```bash execute
echo 'import type { Item } from "./data"; export const faux = (livre: Item) => livre.couleur;' \
  > client/src/pages/catalogue/livres/faux.ts
npx --prefix client vue-tsc --noEmit --project client || true
```

```text attendu
Property 'couleur' does not exist
```

L'erreur arrive sur votre écran, pas sur celui d'un visiteur.

Retirons ce fichier fautif :

```bash execute
rm client/src/pages/catalogue/livres/faux.ts
```

## Quand l'API refuse

L'API répond avec `fields`, un message par case. Le client les range sous les champs, exactement comme les pages du serveur. Vous n'écrivez **aucune** règle deux fois. Une vérification dans l'écran est un confort. Celle de Rust est la vraie.

## Et la session ?

Le client est servi par la même application, sous `/app/`. Le cookie de session suffit, et JavaScript ne le voit pas. Il n'y a donc aucun jeton à ranger dans `localStorage`, où n'importe quel script pourrait le prendre.

## Mettre en ligne

`npm run build --prefix client` prépare des fichiers dans `client/dist`. Le conteneur fourni le fait seul. Sans conteneur, donnez ce dossier dans `FW_CLIENT_DIR`.

## Ce que le client ne fait pas encore

La connexion demande bien le code du téléphone. Mais l'activer, changer de mot de passe, relier Google et recevoir des notifications n'ont pas encore d'écran : ces adresses existent dans l'API, et les pages du serveur les offrent.

## L'erreur classique : un client parce que c'est moderne

Un client double les outils, les mises à jour et les pannes possibles. Si votre application est faite de listes et de formulaires, les pages du serveur vont plus vite à écrire et à charger. Ajoutez un client le jour où un écran le demande vraiment.

## Exercice : serveur ou client ?

1. Un formulaire d'inscription à un atelier.
2. Un plan de la salle où l'on déplace les tables à la souris.
3. Une application de téléphone.
4. La liste des livres, avec recherche.

<details>
<summary>Voir la solution</summary>

1. Pages du serveur.
2. Un client : l'écran change sans cesse, sans parler au serveur à chaque geste.
3. Ni l'un ni l'autre : l'API seule. L'application du téléphone est le client.
4. Pages du serveur. La recherche et le tri y marchent déjà, même sans JavaScript.

</details>

L'essai est fini. Revenons à la branche d'avant, comme si de rien n'était :

```bash execute
git add --all
git commit --quiet --message "Essayer Vue"
git switch --quiet -
rm -r client
```

`git switch -` revient à la branche précédente. Le dossier `client` contenait encore les outils téléchargés, que Git ignore : on l'enlève à la main. L'essai reste dans la branche `essai-vue`, si vous changez d'avis.

## À retenir

1. Les trois frameworks ont les mêmes écrans et les mêmes noms.
2. `fw generate client` après chaque changement d'API.
3. TypeScript montre chaque écran à corriger.
4. Une règle vit dans Rust. L'écran l'affiche.
