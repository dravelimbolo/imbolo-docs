+++
titre = "Sortir un module en service avec fw evolve"
resume = "Donner à un module son propre programme, sans réécrire son code, et savoir ce que cela coûte."
minutes = 45
+++

## Une pièce devient une boutique

Au début, un seul programme suffit. Il est simple à lancer, à comprendre et à surveiller. Un jour, une partie grandit plus vite que les autres.

> **Dans la vie.** Un café fait aussi des gâteaux. Le succès vient, et la cuisine déborde. On ouvre un atelier de l'autre côté de la rue. Les recettes ne changent pas. Mais il faut maintenant traverser la rue, et parfois la rue est barrée.

Un **service** est un module qui a son propre programme.

| On y gagne | On y perd |
|---|---|
| Redémarrer une partie sans arrêter le reste | Un seul programme à surveiller |
| Donner plus de machines à une seule partie | Des appels internes instantanés et sûrs |
| Séparer le travail de deux équipes | Une transaction qui couvre tout |

Si aucune ligne de gauche ne vous manque aujourd'hui, restez avec un seul programme. C'est un vrai conseil : la plupart des applications n'ont jamais besoin de plus. Cette leçon montre que la porte existe.

## Regarder avant de sauter

```bash execute
fw evolve --to microservices --module commandes --plan
```

Le plan n'écrit rien. Il répond à trois questions :

```schema
Ce que dit le plan
Fichiers : ce qui va changer
Appels : ce qui passera désormais par le réseau
Risques : ce qui ne sera plus garanti
```

Cherchez-y `catalogue` et `notifications`. Ces deux appels étaient de simples fonctions ; ils vont traverser le réseau, et le réseau peut tomber.

## Faire le changement

```bash execute
fw evolve --to microservices --module commandes --apply
git merge --ff-only evolution/commandes-microservices
```

Voici ce qui s'est passé :

1. Vos tests ont été lancés avant le changement.
2. Le changement a été fait dans un dossier à part.
3. Les **mêmes** tests ont été lancés après, avec les deux programmes.
4. Tout a réussi, donc une branche a été créée. Sinon, rien n'aurait changé.

Regardez ce qui a bougé dans votre code écrit à la main :

```bash execute
git diff --stat HEAD~1 -- modules contracts
```

Rien. Le module `commandes` appelle toujours `self.catalogue.article(…)`. Seul le branchement a changé : derrière le même contrat, il y a maintenant un appel par le réseau. Voilà pourquoi `Article` devait savoir voyager.

## Le lancer

La commande est la même :

```bash serveur
fw serve
```

Deux programmes tournent. Les adresses n'ont pas changé non plus, car l'application transmet `/api/v1/commandes` au service :

```bash requete
curl -s -c ../session.txt http://127.0.0.1:3000/api/v1/auth/connexion \
  -H 'Content-Type: application/json' \
  -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
curl -s -b ../session.txt http://127.0.0.1:3000/api/v1/commandes/achats \
  -H 'Content-Type: application/json' -d '{"produit":8,"quantite":2}'
```

```text attendu
"produit":"Produit 8","total":160
```

<!-- verifier
sleep 3
curl -sf -b ../session.txt http://127.0.0.1:3000/api/v1/preparation/colis | grep 'Produit 8'
-->

```schema
Un achat, avec deux programmes
Le navigateur : parle seulement à l'application
L'application : transmet au service commandes
Commandes : demande le prix au catalogue, resté dans l'application
L'événement : part vers la préparation, et attend si elle est arrêtée
```

Entre eux, les programmes montrent chacun un certificat et chiffrent tout. Un inconnu sur le même réseau ne peut ni écouter ni se faire passer pour l'un d'eux.

## Ce qui a vraiment changé

| Avant | Maintenant |
|---|---|
| Le catalogue répond toujours | Il peut être injoignable : l'achat échoue proprement |
| Un seul journal à lire | Deux |
| Une transaction pouvait couvrir deux modules | Il faut des étapes que l'on sait annuler |

Sur ce dernier point, le plan s'arrête et vous demande une décision. Une **saga** est une suite d'étapes, chacune avec son annulation.

> **Dans la vie.** Pour un voyage, vous réservez le train puis l'hôtel. Si l'hôtel est complet, vous annulez le train. Ce n'est pas magique : pendant un instant, vous aviez un train sans hôtel.

Notre boutique n'a pas ce cas : la commande et son annonce sont dans la même base, et le colis arrive par un événement.

## Revenir en arrière

Si le service n'apporte rien, on peut le ramener :

```bash
fw evolve --to monolithe-modulaire --module commandes --plan
```

Une évolution qui vient d'être fusionnée s'annule aussi avec `fw evolve rollback`. Dans les deux cas, le code revient ; les données écrites entre-temps dans la base du service sont à reprendre vous-même.

## Exercice : lire un plan

Demandez le plan pour un autre module, sans l'appliquer :

```bash execute
fw evolve --to microservices --module catalogue --plan
```

1. Quel module l'appelle ?
2. Serait-ce une bonne idée de le sortir ?

<details>
<summary>Voir la solution</summary>

1. `commandes` : chaque achat demande un prix au catalogue.
2. Rien ne le justifie ici. Le catalogue est petit, et chaque achat dépendrait d'un programme de plus. Une bonne raison serait, par exemple, une vitrine lue par des millions de personnes alors que peu achètent.

Savoir dire non à une évolution fait partie du métier.

</details>

```bash execute
fw check --only format,architecture,lint
```

## À retenir

1. Un service coûte plus qu'il n'en a l'air : ne sortez un module que pour une raison précise.
2. `--plan` montre les effets, `--apply` change une branche à part.
3. Le code du module ne change pas, grâce au contrat.
4. Un appel par le réseau peut échouer.
