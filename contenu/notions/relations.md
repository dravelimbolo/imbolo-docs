+++
titre = "Relier les données"
resume = "Un auteur et ses livres, un livre et ses étiquettes : choisir la bonne relation et la faire garantir par la base."
minutes = 45
+++

## Des fils entre les fiches

> **Dans la vie.** Sur la fiche d'un livre, on n'écrit pas toute la vie de l'auteur. On écrit son numéro. Si l'auteur change de nom, une seule fiche est corrigée.

Une **relation** est ce numéro : une ligne en désigne une autre. La colonne qui le contient s'appelle une **clé étrangère**.

```schema
Les relations possibles
Plusieurs vers un : plusieurs livres ont le même auteur
Un vers plusieurs : un auteur a plusieurs livres, vu dans l'autre sens
Un vers un : un auteur a une seule biographie
Plusieurs vers plusieurs : un livre a des étiquettes, une étiquette a des livres
```

Pour choisir, posez la question dans les deux sens :

| Question | Réponse | Relation | À écrire |
|---|---|---|---|
| Un livre a combien d'auteurs ? Un auteur a combien de livres ? | Un, plusieurs | Plusieurs vers un | `auteur:Auteur` |
| Un auteur a combien de biographies ? Une biographie a combien d'auteurs ? | Une, un | Un vers un | `auteur:Auteur,unique` |
| Une sélection a combien de livres ? Un livre est dans combien de sélections ? | Plusieurs, plusieurs | Plusieurs vers plusieurs | `livres:Livre,many` |

Une seule règle vaut pour les trois : la fiche désignée se crée **avant** celle qui la désigne. On ne peut pas noter le numéro d'une fiche qui n'existe pas.

Cette leçon suit un modèle simple, avec un seul auteur par livre.

## Plusieurs vers un

C'est la relation la plus courante, et vous l'avez déjà : `auteur:Auteur` dans la commande des livres. La majuscule dit à `fw` que ce n'est pas un type ordinaire, mais une autre fiche.

Voici ce qui est vraiment rangé :

| Table des livres | `titre` | `auteur_id` |
|---|---|---|
| Livre 1 | Le fleuve | 1 |
| Livre 2 | Court | 1 |

| Table des auteurs | `nom` |
|---|---|
| Auteur 1 | Aya Mba |

Le nom « Aya Mba » n'est écrit qu'une fois. Les livres gardent seulement son numéro.

| Où | Ce que `fw` a écrit | À quoi cela sert |
|---|---|---|
| Table | Une colonne `auteur_id` et sa clé étrangère | La base refuse un numéro inconnu |
| Table | Un index sur `auteur_id` | Retrouver vite les livres d'un auteur |
| API | `auteur_id` à l'envoi | Le programme dit quel auteur |
| API | Le nom `auteur` en plus dans la réponse | Éviter une deuxième demande |
| Page | Une liste de choix | La personne lit des noms, pas des numéros |
| Service | Le refus d'un auteur absent | Une phrase claire, sous le bon champ |

La base et le service veillent ensemble :

```bash serveur
fw serve
```

```bash requete
curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres -H 'Content-Type: application/json' \
  -d '{"titre":"Orphelin","pages":10,"disponible":true,"auteur_id":99}'
echo
curl -s -w '\n%{http_code}\n' -b ../moi.txt -X DELETE http://127.0.0.1:3000/api/v1/catalogue/auteurs/1
```

```text attendu
"auteur_id":"cet élément n'existe pas"
un élément lié empêche cette action
409
```

Un livre ne peut pas désigner un auteur absent. Et l'on ne peut pas supprimer un auteur tant qu'il a des livres : ses livres deviendraient orphelins.

Un livre sans auteur connu ? Écrivez `auteur:Auteur?` : le lien devient facultatif.

## Un vers plusieurs

C'est la **même** relation, lue de l'autre côté. Rien à ajouter dans la base. Les livres d'un auteur sont les livres dont `auteur_id` vaut son numéro :

```bash requete
curl -s -b ../moi.txt 'http://127.0.0.1:3000/api/v1/catalogue/livres?auteur_id=1&sort=titre'
```

```text attendu
"titre":"Court"
"titre":"Le fleuve"
```

La page des livres propose ce filtre dans une liste. On ne range jamais la liste des livres dans la fiche de l'auteur : il faudrait alors corriger deux endroits à chaque ajout, et un jour on en oublierait un.

## Un vers un

Une biographie est longue, et rarement lue. On la range à part. C'est un lien ordinaire, avec une promesse de plus : **pas deux fois le même auteur**. Cette promesse est l'attribut `unique` :

```bash execute
fw generate resource Biographie resume:longtext auteur:Auteur,unique --module catalogue --label resume=Résumé
fw migrate
```

```schema
Une biographie arrive pour l'auteur 1
Le service : l'auteur 1 existe-t-il ?
La base : une autre biographie désigne-t-elle déjà l'auteur 1 ?
Non : la fiche est rangée, réponse 201
Oui : la fiche est refusée, réponse 409
```

```bash serveur
fw serve
```

```bash requete
for essai in 1 2; do
  curl -s -w ' %{http_code}\n' -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/biographies \
    -H 'Content-Type: application/json' -d '{"resume":"Née près du fleuve.","auteur_id":1}'
done
```

```text attendu
201
"auteur_id":"cette valeur existe déjà"
409
```

La première est acceptée, la deuxième refusée, et la réponse nomme le champ.

> **Dans la vie.** Une place de parking numérotée : le panneau dit « une voiture par place », et la barrière le garantit même quand deux voitures arrivent en même temps.

C'est pour cela que la promesse est dans la base, et pas seulement dans le code. Deux demandes au même instant passeraient toutes les deux un contrôle écrit en Rust.

Pourquoi ne pas ajouter `resume` directement à l'auteur ? C'est souvent la bonne réponse. Séparez quand la partie est lourde, rarement lue, ou réservée à d'autres personnes.

## Plusieurs vers plusieurs

La bibliothèque compose des sélections : « Voyages », « Été ». Une sélection contient plusieurs livres. Un livre apparaît dans plusieurs sélections. Une seule colonne ne suffit plus, ni d'un côté ni de l'autre.

La solution est une **table du milieu**. Chacune de ses lignes dit : « cette sélection contient ce livre ».

| Sélection | Livre |
|---|---|
| Voyages | Le fleuve |
| Voyages | Court |
| Été | Court |

> **Dans la vie.** Au club de sport, une feuille à part porte deux colonnes : la personne et l'activité. On ne réécrit ni les personnes ni les activités, on ajoute une ligne par inscription.

Vous n'avez pas à dessiner cette table. L'attribut `many`, « plusieurs » en anglais, la demande :

```bash execute
fw generate resource Etiquette nom:text,unique --module catalogue \
  --label Etiquette=Étiquette --label etiquettes=Étiquettes
fw generate resource Selection titre:text,unique livres:Livre,many etiquettes:Etiquette,many --module catalogue \
  --label Selection=Sélection --label selections=Sélections --label etiquettes=Étiquettes
fw migrate
```

Une ressource peut donc avoir plusieurs listes. Celle-ci choisit des livres et des étiquettes.

| Où | Ce que `fw` a écrit |
|---|---|
| Base | Une table `catalogue_selections_livres`, avec deux colonnes : la sélection et le livre |
| API | `livres_ids`, la liste des numéros à envoyer, et `livres`, la liste des titres à lire |
| Page | Une case à cocher par livre |
| Filtre | `?livres_ids=2` : les sélections qui contiennent le livre 2 |

```bash serveur
fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue
envoyer() { curl -s -w ' %{http_code}\n' -b ../moi.txt -X "$1" $A/$2 -H 'Content-Type: application/json' -d "$3"; }
for nom in voyage jeunesse; do envoyer POST etiquettes "{\"nom\":\"$nom\"}" > /dev/null; done
envoyer POST selections '{"titre":"Voyages","livres_ids":[1,2],"etiquettes_ids":[1]}'
envoyer POST selections '{"titre":"Été","livres_ids":[2],"etiquettes_ids":[]}'
envoyer POST selections '{"titre":"Perdue","livres_ids":[99],"etiquettes_ids":[]}'
```

```text attendu
"livres_ids":[1,2]
"livres":["Le fleuve","Court"]
"etiquettes":["voyage"]
201
201
"livres_ids":"cet élément n'existe pas"
422
```

La réponse rend les numéros et les titres dans le même ordre, celui de leur création. Une liste vide est permise : une sélection peut attendre ses livres.

La question se pose aussi dans l'autre sens. Dans quelles sélections se trouve « Court », le livre 2 ?

```bash requete
curl -s -b ../moi.txt 'http://127.0.0.1:3000/api/v1/catalogue/selections?livres_ids=2&sort=titre' | grep -o '"titre":"[^"]*"'
```

```text attendu
"titre":"Voyages"
"titre":"Été"
```

### Changer la liste

On envoie toujours la liste **complète**. Imbolo la compare à l'ancienne et fait le nécessaire :

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue
envoyer() { curl -s -w ' %{http_code}\n' -b ../moi.txt -X "$1" $A/$2 -H 'Content-Type: application/json' -d "$3"; }
envoyer PUT selections/1 '{"titre":"Voyages","livres_ids":[1],"etiquettes_ids":[1]}'
envoyer DELETE etiquettes/1 ''
```

```text attendu
"livres":["Le fleuve"]
200
un élément lié empêche cette action
409
```

| Action | Ce qui arrive aux liens |
|---|---|
| Envoyer `[1]` à la place de `[1,2]` | Le livre 2 sort de la sélection, il reste dans le catalogue |
| Envoyer `[]` | La sélection devient vide |
| Envoyer deux fois le même numéro | Il compte une seule fois |
| Supprimer la sélection | Ses liens partent avec elle, jamais les livres |
| Supprimer un livre encore choisi | Refusé, avec 409 |

La sélection et ses liens sont enregistrés **ensemble**. Si quelque chose échoue au milieu, rien n'est gardé. Ce « tout ou rien » s'appelle une **transaction**.

### De quel côté écrire `many` ?

D'un seul côté : celui que la personne remplit. On ouvre une sélection et on coche des livres, donc `many` va dans `Selection`. L'autre sens se lit avec le filtre.

### Quand le lien a sa propre histoire

`many` retient seulement « ces deux-là sont liés ». Parfois, le lien porte une information : la **date** d'une inscription, la **quantité** d'un produit dans une commande. Il devient alors une vraie fiche, avec un vrai nom et deux liens simples :

```bash
fw generate resource Inscription seance:Seance lecteur:Lecteur date:date present:bool --module agenda
```

Un lien simple désigne une ressource **du même module**. Cette commande suppose donc que `Seance` et `Lecteur` existent déjà dans `agenda`. S'il en manque une, `fw` s'arrête et la nomme, sans rien écrire.

| Question | Réponse |
|---|---|
| Le lien n'a rien à raconter | `many` |
| Le lien a une date, une quantité, un état | Une fiche du milieu |

## Entre deux modules

Un prêt, du module `prets`, concerne un livre du module `catalogue`. Ici, **pas de clé étrangère** : les deux modules pourraient un jour vivre dans deux bases.

| Dans le même module | Entre deux modules |
|---|---|
| `auteur:Auteur` | `livre:int` |
| La base vérifie | Le contrat vérifie |
| Le nom arrive tout seul | On le demande par le contrat |

La leçon [Modules et contrats](/imbolo/contrats/) montre ce cas en entier.

## L'erreur classique : une liste dans une case

`etiquettes:text` avec « voyage, jeunesse » semble plus rapide. Puis viennent les questions : combien de livres « jeunesse » ? Comment renommer une étiquette ? Et « jeunesse » trouve aussi « jeunesse adulte ».

> **Dans la vie.** Un carnet d'adresses où l'on écrit trois numéros sur la même ligne marche bien, jusqu'au jour où l'un d'eux change.

Dès qu'une case contient une virgule, il manque sans doute un `many`.

## Exercice : trouver la relation

Pour chaque cas, dites la relation et la commande. `Livre` et `Lecteur` existent déjà dans le même module.

1. Un exemplaire abîmé du « Fleuve », puis un autre : un livre a plusieurs exemplaires.
2. Un atelier accueille plusieurs lecteurs, et un lecteur va à plusieurs ateliers.
3. Un lecteur possède une seule carte.

<details>
<summary>Voir la solution</summary>

| Cas | Relation | Commande |
|---|---|---|
| Exemplaires | Plusieurs vers un | `fw generate resource Exemplaire etat:choice=bon/abime livre:Livre --module catalogue` |
| Ateliers | Plusieurs vers plusieurs | `fw generate resource Atelier titre:text lecteurs:Lecteur,many --module catalogue` |
| Carte | Un vers un | `fw generate resource Carte numero:text,unique lecteur:Lecteur,unique --module catalogue` |

Pour les exemplaires, le lien se place du côté « plusieurs ». Pour la carte, on choisit le côté qui arrive après l'autre : le lecteur existe avant sa carte. Pour l'atelier, si l'on veut aussi noter qui était présent, on prend une fiche du milieu : `Inscription`.

</details>

```bash execute
cargo test --quiet -p catalogue
cargo test --quiet --test catalogue_biographies --test catalogue_selections
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Relier les auteurs, les livres et les étiquettes"
```

## À retenir

1. Plusieurs vers un : `auteur:Auteur`. Le numéro se range du côté « plusieurs ».
2. Un vers un : `auteur:Auteur,unique`.
3. Plusieurs vers plusieurs : `livres:Livre,many`, du côté que l'on remplit.
4. Un lien qui a une date ou une quantité devient une fiche.
5. Une promesse importante se confie à la base.
