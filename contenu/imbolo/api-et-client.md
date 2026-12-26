+++
titre = "Une API et un client React, Vue ou Angular"
resume = "Séparer l'écran et les données, et rester d'accord quand l'un des deux change."
minutes = 45
+++

## Le comptoir et la cuisine

Jusqu'ici, Rust préparait des pages complètes. On peut aussi séparer le travail : Rust donne les données, une application JavaScript dessine l'écran dans le navigateur.

> **Dans la vie.** Dans un restaurant, le menu est un accord entre la salle et la cuisine. La salle ne sait pas cuisiner, la cuisine ne connaît pas les clients. Tant que chacun respecte le menu, on peut repeindre la salle ou changer de four. Une **API** est ce menu : la liste de ce que l'on peut demander, et de ce que l'on recevra.

| Choix | Convient à |
|---|---|
| Pages du serveur | Gestion, formulaires, site simple, une seule équipe |
| Client React, Vue ou Angular | Écrans très vivants, équipe qui connaît déjà l'un d'eux |
| API seule | Application mobile, programme d'un partenaire |

Un projet peut avoir les deux. Si vos pages suffisent, rien ne vous oblige à ajouter un client : c'est une pièce de plus à entretenir.

## Lire le menu

Votre API existe déjà. En développement, l'adresse `/docs` la présente avec **Swagger**, et permet d'essayer chaque demande.

```bash serveur
fw serve
```

```bash requete
curl -s http://127.0.0.1:3000/api/v1/catalogue/produits/1
```

```text attendu
"nom":"Produit 1"
```

Cette documentation est écrite à partir de vos routes : elle ne peut pas être en retard sur le code.

## Pourquoi `/api/v1` ?

Une page du site change en même temps que le serveur. Une application déjà installée sur un téléphone, non : elle parle encore comme au jour de son installation.

> **Dans la vie.** Un restaurant change sa carte. Les habitués commandent encore « le numéro 4 ». Si le numéro 4 devient un autre plat, ils sont servis de travers. Mieux vaut imprimer une carte 2 et garder la carte 1 quelque temps.

`v1` est le numéro de la carte.

| Changement | Même version ? |
|---|---|
| Ajouter un champ à une réponse | Oui |
| Ajouter une nouvelle adresse | Oui |
| Retirer un champ, ou changer son type | Non |
| Rendre obligatoire un champ qui ne l'était pas | Non |

Imbolo pose `/api/v1` devant toutes les adresses de l'API. Dans le code d'un module, vous écrivez seulement `/produits`. Les pages, elles, n'ont pas de version.

## Ajouter le client

Il faut [Node](https://nodejs.org/fr) 22.23, 24.15, 26 ou plus récent. Cette leçon prend React. Pour un autre, remplacez `react` par `vue` ou `angular` : les écrans sont les mêmes, écrits selon les habitudes de chacun.

```bash execute
fw add react
npm ci --prefix client
fw generate client
```

`fw add react` a créé le dossier `client`, avec un écran pour chaque ressource existante et pour les comptes.

En développement, deux programmes tournent ensemble. Dans un premier terminal, `fw serve`. Dans un second :

```bash
npm run dev --prefix client
```

Ouvrez `http://localhost:5173/app/`. Modifiez un écran : il change sans recharger la page.

## Rester d'accord

Que se passe-t-il si Rust renomme une case et que l'écran l'ignore ? D'habitude, la panne apparaît chez les visiteurs. Ici, l'accord est vérifié :

```schema
De Rust à l'écran
Les routes Rust : disent ce que l'API donne
fw generate client : écrit cet accord dans client/openapi.json
Les types TypeScript : sont créés à partir de l'accord
Les écrans : sont refusés s'ils demandent autre chose
```

> **Dans la vie.** Quand la cuisine retire un plat, on réimprime le menu. La personne en salle voit tout de suite qu'elle ne peut plus le proposer.

La règle à retenir : après un changement d'API, lancez `fw generate client`.

## Modifier un écran

La liste montre les prix en centimes. Écrivons une fonction qui les affiche en euros :

```ts modifier client/src/api/display.ts
 import { t } from "./language";
 
+/** Prix en euros, à partir des centimes. */
+export function shownPrice(cents: number) {
+  return `${(cents / 100).toFixed(2).replace(".", ",")} €`;
+}
+
```

```tsx modifier client/src/pages/catalogue/produits/Elements.tsx
-import { shown } from "../../../api/display";
+import { shown, shownPrice } from "../../../api/display";
```

```tsx modifier client/src/pages/catalogue/produits/Elements.tsx
-            <td data-libelle={t("Prix")}>{shown(item.prix)}</td>
+            <td data-libelle={t("Prix")}>{shownPrice(item.prix)}</td>
```

`Elements.tsx` dessine la liste. `Champs.tsx`, à côté, contient les saisies du formulaire et la fiche.

L'écran React demande encore de se connecter avant de montrer cette liste. C'est la ligne `isPublic` de `routes.ts`, à côté : passez-la à `true` si votre client doit aussi être une vitrine. Le test de l'écran surveille ce choix, comme ceux de Rust à la leçon précédente.

Vérifiez le client. Cette commande contrôle les types, le style et les tests :

```bash execute
npm run check --prefix client
```

## Où est rangée la session ?

Dans beaucoup de projets, le client garde un jeton dans la mémoire du navigateur, où n'importe quel script de la page peut le lire. Ici, l'application sert le client elle-même, sous `/app/`. La session reste dans un cookie que JavaScript ne voit pas.

Et comme toujours : masquer un bouton dans React ne protège rien. L'API vérifie les droits à chaque demande.

## L'erreur classique : oublier un des deux programmes

Si l'écran affiche une erreur de connexion, vérifiez que `fw serve` tourne encore dans l'autre terminal. Sur le port 5173, seul l'écran est servi : il transmet les demandes au port 3000.

## Exercice : la fiche d'un produit

La liste est juste, mais la fiche et la page de suppression montrent encore le prix en centimes. Affichez-le en euros.

1. Ouvrez `Champs.tsx`. Cherchez `Contenu`, pour la fiche, puis `Details`, pour la suppression.
2. Importez puis employez la fonction que vous venez d'écrire.
3. Relancez `npm run check --prefix client`.

<details>
<summary>Voir la solution</summary>

```tsx modifier client/src/pages/catalogue/produits/Champs.tsx
-import { shown } from "../../../api/display";
+import { shown, shownPrice } from "../../../api/display";
```

```tsx modifier client/src/pages/catalogue/produits/Champs.tsx
           <dt>{t("Prix")}</dt>
-          <dd>{shown(item.prix)}</dd>
+          <dd>{shownPrice(item.prix)}</dd>
```

```tsx modifier client/src/pages/catalogue/produits/Champs.tsx
         <dt>{t("Prix")}</dt>
-        <dd>{shown(item.prix)}</dd>
+        <dd>{shownPrice(item.prix)}</dd>
```

La règle « comment écrire un prix » est à un seul endroit. Pour ajouter un séparateur de milliers, vous changerez une fonction, pas dix écrans.

</details>

```bash execute
npm run check --prefix client
fw check --skip audit
git add --all
git commit --quiet --message "Ajouter le client React"
```

## À retenir

1. Une API est un accord entre les données et l'écran.
2. `fw add react`, `vue` ou `angular` crée les écrans déjà reliés.
3. Après un changement d'API, `fw generate client` montre ce qui ne va plus.
4. La sécurité reste dans l'API, jamais dans l'écran.
