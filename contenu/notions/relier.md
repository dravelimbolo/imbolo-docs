+++
titre = "Relier un écran React, Vue ou Angular à Rust"
resume = "Suivre une donnée de la base jusqu'au navigateur, puis écrire le même écran dans les trois frameworks."
minutes = 45
+++

## Le voyage d'une donnée

> **Dans la vie.** Un colis passe de main en main : l'entrepôt, le camion, le livreur, vous. Chacun lit la même étiquette. Si l'étiquette est fausse, tout le monde se trompe de la même façon. Il faut donc une seule étiquette, imprimée une seule fois.

Ici, l'étiquette est `openapi.json`.

```schema
De la base au navigateur
Rust : la route rend une CarteResponse
openapi.json : l'étiquette, écrite par fw
Le client généré : la fonction d'appel et ses types
data.ts : un nom court pour cette fonction
useQuery : appelle, attend, garde la réponse
L'écran : affiche la valeur
```

Les quatre premières étapes sont **les mêmes** pour React, Vue et Angular. Seules les deux dernières changent.

## Qui répond à quelle adresse ?

En développement, deux programmes tournent. Le navigateur ne parle qu'à un seul :

| Adresse demandée sur le port 5173 | Qui répond |
|---|---|
| `/app/…` | Le serveur de l'écran : React, Vue ou Angular |
| Tout le reste, comme `/api/v1/…` | Il transmet à Rust, sur le port 3000 |

Pour le navigateur, tout vient de la même adresse. Le cookie de session voyage donc sans réglage, le contrôle CSRF passe, et il n'y a pas de CORS à ouvrir. En ligne, un seul programme reste : Rust sert aussi les fichiers de l'écran, sous `/app/`.

```schema
Un clic sur l'écran
Le composant : demande carte("1")
Le navigateur : envoie GET /api/v1/… avec le cookie
Rust : vérifie le droit, puis appelle le service
La réponse : une valeur, ou une erreur avec son message
```

## L'écran à écrire

Nous affichons la carte d'un auteur, celle de la leçon [Route, contrôleur, service, repository](/notions/couches/). Tout écran qui parle à un serveur a trois états. En oublier un est la faute la plus courante :

| État | Ce que l'on montre |
|---|---|
| En attente | « Chargement… » |
| Refusé | Le message de Rust : « la date de naissance manque » |
| Reçu | Les initiales |

## Avec React

```bash execute
git switch --quiet --create essai-react
fw add react
npm ci --prefix client --no-fund
fw generate client
```

La fonction d'appel existe déjà : `getCatalogueAuteursByIdCarte`. Son nom vient de la méthode et de l'adresse. Donnons-lui un nom court dans `data.ts` :

```ts modifier client/src/pages/catalogue/auteurs/data.ts
   getCatalogueAuteursById,
+  getCatalogueAuteursByIdCarte,
```

```ts modifier client/src/pages/catalogue/auteurs/data.ts
+/** Initiales de la carte. Refusé si la date de naissance manque. */
+export const carte = (id: string) =>
+  call(getCatalogueAuteursByIdCarte({ path: { id } }));
+
 /** Sans identifiant, crée l'élément. */
```

`call` rend la valeur, ou lève une `ApiError` avec le message de Rust et les champs refusés.

L'écran :

```tsx fichier client/src/pages/catalogue/auteurs/Carte.tsx
import { useQuery } from "@tanstack/react-query";
import { useParams } from "react-router";

import { t } from "../../../api/language";
import { Alerte } from "../../../ui";
import { carte } from "./data";
import { KEY } from "./queries";

/** Carte d'un auteur, prête à imprimer. */
export function Carte() {
  const { id = "" } = useParams();
  const { data, error, isPending } = useQuery({
    queryKey: [...KEY, "carte", id],
    queryFn: () => carte(id),
  });
  if (isPending) return <p role="status">{t("Chargement…")}</p>;
  if (error) return <Alerte genre="erreur">{error.message}</Alerte>;
  return <h1>{data.initiales}</h1>;
}
```

| Morceau | Ce qu'il fait |
|---|---|
| `useParams()` | Lit le numéro dans l'adresse de la page |
| `useQuery({ … })` | Pose la question, garde la réponse et redessine l'écran quand elle arrive |
| `queryKey` | Le nom de cette réponse en mémoire. Il contient `id` : l'auteur 1 et l'auteur 2 ont chacun la leur |
| `queryFn` | Comment obtenir la réponse |
| `if (isPending) return …` | Premier état : on attend |
| `if (error) return …` | Deuxième état : Rust a refusé, et sa phrase est montrée |
| `data.initiales` | Troisième état. TypeScript sait ici que `data` existe, car les deux autres cas sont déjà partis |
| `role="status"` | Un lecteur d'écran annonce « Chargement… » |

Son adresse :

```ts modifier client/src/pages/catalogue/auteurs/routes.ts
     { path: ":id", lazy: form },
+    {
+      path: ":id/carte",
+      lazy: async () => ({ Component: (await import("./Carte")).Carte }),
+    },
```

```bash execute
npm run check --prefix client
```

```text attendu
passed
```

Lancez `fw serve`, puis `npm run dev --prefix client` dans un autre terminal. L'écran est à l'adresse `http://localhost:5173/app/catalogue/auteurs/1/carte`.

Gardons `data.ts`, puis rangeons cet essai :

```bash execute
cp client/src/pages/catalogue/auteurs/data.ts ../data.ts
git add --all
git commit --quiet --message "Essayer React"
git switch --quiet -
rm -r client
```

## Avec Vue

La branche de la leçon précédente contient déjà le client Vue. `data.ts` est le même fichier, au mot près :

```bash execute
git switch --quiet essai-vue
npm ci --prefix client --no-fund
fw generate client
cp ../data.ts client/src/pages/catalogue/auteurs/data.ts
```

```html fichier client/src/pages/catalogue/auteurs/Carte.vue
<script setup lang="ts">
import { useQuery } from "@tanstack/vue-query";

import { t } from "../../../api/language";
import { Alerte } from "../../../ui";
import { carte } from "./data";
import { KEY } from "./queries";

const { id } = defineProps<{ id: string }>();
const { data, error, isPending } = useQuery({
  queryKey: [...KEY, "carte", id],
  queryFn: () => carte(id),
});
</script>

<template>
  <p v-if="isPending" role="status">{{ t("Chargement…") }}</p>
  <Alerte v-else-if="error" genre="erreur">{{ error.message }}</Alerte>
  <h1 v-else>{{ data?.initiales }}</h1>
</template>
```

| Morceau | Ce qu'il fait |
|---|---|
| `<script setup>` | Le code. Tout ce qui y est déclaré sert directement dans le gabarit |
| `defineProps<{ id: string }>()` | Reçoit le numéro. C'est `props: true`, plus bas, qui le donne |
| `useQuery({ … })` | La même question que dans React, avec la même clé |
| `v-if`, `v-else-if`, `v-else` | Les trois états. Un seul est dessiné |
| `data?.initiales` | Le `?` dit : « si `data` existe » |

```ts modifier client/src/pages/catalogue/auteurs/routes.ts
       meta: { title: `${t("Auteur")} : ${t("modification")}` },
     },
+    {
+      path: ":id/carte",
+      component: () => import("./Carte.vue"),
+      props: true,
+      meta: { title: t("Carte") },
+    },
```

```bash execute
npm run check --prefix client
```

```text attendu
passed
```

```bash execute
git add --all
git commit --quiet --message "Essayer la carte avec Vue"
git switch --quiet -
rm -r client
```

## Avec Angular

```bash execute
git switch --quiet --create essai-angular
fw add angular
npm ci --prefix client --no-fund
fw generate client
cp ../data.ts client/src/pages/catalogue/auteurs/data.ts
```

```ts fichier client/src/pages/catalogue/auteurs/carte.ts
import { Component, input } from "@angular/core";
import { injectQuery } from "@tanstack/angular-query";

import { t } from "../../../api/language";
import { Alerte } from "../../../ui";
import { carte } from "./data";
import { KEY } from "./queries";

/** Carte d'un auteur, prête à imprimer. */
@Component({
  selector: "app-catalogue-auteurs-carte",
  imports: [Alerte],
  template: `
    @if (found.isPending()) {
      <p role="status">{{ t("Chargement…") }}</p>
    } @else if (found.error(); as error) {
      <app-alerte genre="erreur">{{ error.message }}</app-alerte>
    } @else {
      <h1>{{ found.data()?.initiales }}</h1>
    }
  `,
})
export class Carte {
  protected readonly t = t;

  /** Lu dans l'adresse. */
  readonly id = input.required<string>();

  protected readonly found = injectQuery(() => ({
    queryKey: [...KEY, "carte", this.id()],
    queryFn: () => carte(this.id()),
  }));
}
```

| Morceau | Ce qu'il fait |
|---|---|
| `@Component({ … })` | La fiche du composant : son nom, ce qu'il emploie, son gabarit |
| `imports: [Alerte]` | Un composant employé dans le gabarit doit être annoncé ici |
| `input.required<string>()` | Reçoit le numéro lu dans l'adresse |
| `this.id()` | Avec des parenthèses : c'est un **signal**, une valeur qui prévient quand elle change |
| `injectQuery(() => ({ … }))` | La même question. La petite fonction permet de la reposer si `id` change |
| `@if`, `@else if`, `@else` | Les trois états |

```ts modifier client/src/pages/catalogue/auteurs/routes.ts
       title: `${t("Auteur")} : ${t("modification")} | bibliotheque`,
       loadComponent: form,
     },
+    {
+      path: ":id/carte",
+      title: `${t("Carte")} | bibliotheque`,
+      loadComponent: async () => (await import("./carte")).Carte,
+    },
```

```bash execute
npm run check --prefix client
```

```text attendu
passed
```

## Les trois côte à côte

| Étape | React | Vue | Angular |
|---|---|---|---|
| Lire `1` dans l'adresse | `useParams()` | `defineProps` | `input.required()` |
| Demander | `useQuery({…})` | `useQuery({…})` | `injectQuery(() => ({…}))` |
| Tester un état | `if (isPending) return …` | `v-if="isPending"` | `@if (found.isPending())` |
| Afficher | `{data.initiales}` | `{{ data?.initiales }}` | `{{ found.data()?.initiales }}` |
| Fichier | `Carte.tsx` | `Carte.vue` | `carte.ts` |

Vous savez lire l'un ? Vous venez de lire les deux autres.

## Envoyer un formulaire

Le chemin est le même, dans l'autre sens. Ouvrez `Formulaire` dans le dossier d'une ressource :

```schema
De l'écran à la base
Le formulaire : la personne clique sur Enregistrer
read : transforme les textes en nombres, dates et cases
save : envoie POST ou PUT
Rust : vérifie, enregistre, ou répond 422 avec fields
Refusé : chaque message se place sous son champ
Accepté : la liste gardée est oubliée, puis relue
```

La dernière étape s'écrit `invalidateQueries({ queryKey: KEY })`. Sans elle, le livre est bien enregistré, mais la liste montre encore l'ancienne version.

> **Dans la vie.** Vous corrigez un numéro dans le répertoire du bureau. La copie collée sur le frigo, elle, ne change pas toute seule. Il faut la jeter et en faire une nouvelle.

`KEY` est le nom de cette copie. Tout ce qui commence par lui est relu.

## La panne et son coupable

| Vous voyez | Cherchez ici |
|---|---|
| « connexion impossible » | `fw serve` est-il lancé, sur le port attendu ? |
| `getCatalogue… is not exported` | `fw generate client`, puis `npm run api --prefix client` |
| 401 sur chaque écran | Connectez-vous dans l'écran, sur le port 5173 |
| « Failed to fetch », et « CORS » dans la console | L'écran appelle `http://127.0.0.1:3000` en toutes lettres. Laissez le chemin sans adresse |
| La liste n'a pas changé | `invalidateQueries` oublié |

## L'erreur classique : écrire l'adresse à la main

```tsx
// À éviter
const reponse = await fetch("http://127.0.0.1:3000/api/v1/catalogue/auteurs/1/carte");
const data = await reponse.json();
```

Quatre problèmes en deux lignes : l'adresse sera fausse en ligne, le navigateur bloque la réponse, car elle vient d'une autre adresse, une réponse 409 est lue comme une réussite, et `data` accepte n'importe quel nom de champ. La fonction créée par `fw` règle les quatre.

## Exercice : l'état oublié

Un collègue écrit cet écran React. Tout marche chez lui. Que voit une personne dont la connexion est lente ? Et une personne qui ouvre un auteur sans date de naissance ?

```tsx
const { data } = useQuery({ queryKey: [...KEY, "carte", id], queryFn: () => carte(id) });
return <h1>{data?.initiales}</h1>;
```

<details>
<summary>Voir la solution</summary>

Toutes les deux voient un titre vide. La première croit que la page est cassée. La seconde ne saura jamais que la date manque, alors que Rust a envoyé l'explication.

La correction : lire aussi `isPending` et `error`, et montrer quelque chose dans les trois cas. Coupez le réseau dans les outils du navigateur pour vérifier.

</details>

```bash execute
git add --all
git commit --quiet --message "Essayer la carte avec Angular"
git switch --quiet -
rm -r client
```

Vos trois essais restent dans leurs branches. La suite du cours continue sans client.

## À retenir

1. Une seule étiquette : `openapi.json`. Les types viennent d'elle.
2. Le navigateur ne connaît qu'une adresse, donc ni CORS ni jeton.
3. Trois états : en attente, refusé, reçu.
4. Après un envoi réussi, on relit ce qui a changé.
