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

| Question | Réponse | Relation |
|---|---|---|
| Un livre a combien d'auteurs ? Un auteur a combien de livres ? | Un, plusieurs | Plusieurs vers un |
| Un auteur a combien de biographies ? Une biographie a combien d'auteurs ? | Une, un | Un vers un |
| Un livre a combien d'étiquettes ? Une étiquette a combien de livres ? | Plusieurs, plusieurs | Plusieurs vers plusieurs |

Cette leçon suit un modèle simple, avec un seul auteur par livre.

## Plusieurs vers un

C'est la relation la plus courante, et vous l'avez déjà : `auteur:Auteur` dans la commande des livres.

| Où | Ce que `fw` a écrit |
|---|---|
| Table | Une colonne `auteur_id`, sa clé étrangère et un index |
| API | `auteur_id` à l'envoi, le nom `auteur` en plus dans la réponse |
| Page | Une liste de choix |
| Service | Le refus d'un auteur absent |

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

Une biographie est longue, et rarement lue. On la range à part. C'est un lien ordinaire, avec une promesse de plus : **pas deux fois le même auteur**.

```bash execute
fw generate resource Biographie resume:text auteur:Auteur --module catalogue --label resume=Résumé
```

`fw` a écrit une relation « plusieurs vers un ». Il n'a pas de commande pour la promesse : c'est une petite migration, avec un index `unique`.

```rust modifier modules/catalogue/src/adapters/persistence/biographie.rs
-    vec![Box::new(CreateTable)]
+    vec![Box::new(CreateTable), Box::new(UneParAuteur)]
 }
```

```rust modifier modules/catalogue/src/adapters/persistence/biographie.rs
+/// Un auteur a une seule biographie.
+struct UneParAuteur;
+
+impl MigrationName for UneParAuteur {
+    fn name(&self) -> &'static str {
+        "m20270106_090000_une_biographie_par_auteur"
+    }
+}
+
+#[async_trait]
+impl MigrationTrait for UneParAuteur {
+    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
+        let mut index = Index::create();
+        index
+            .name("une_biographie_par_auteur")
+            .table(Alias::new(TABLE))
+            .col(Alias::new("auteur_id"))
+            .unique();
+        manager.create_index(index).await
+    }
+
+    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
+        let mut index = Index::drop();
+        index
+            .name("une_biographie_par_auteur")
+            .table(Alias::new(TABLE));
+        manager.drop_index(index).await
+    }
+}
+
 struct CreateTable;
```

```bash execute
fw migrate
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
cette valeur existe déjà
409
```

La première est acceptée, la deuxième refusée. Imbolo a reconnu le refus de la base et l'a traduit en 409.

> **Dans la vie.** Une place de parking numérotée : le panneau dit « une voiture par place », et la barrière le garantit même quand deux voitures arrivent en même temps.

C'est pour cela que la promesse est dans la base, et pas seulement dans le code. Deux demandes au même instant passeraient toutes les deux un contrôle écrit en Rust.

## Plusieurs vers plusieurs

Un livre a plusieurs étiquettes : « voyage », « jeunesse ». Une étiquette marque plusieurs livres. Une seule colonne ne suffit plus, ni d'un côté ni de l'autre.

La solution est une **table du milieu**. Chacune de ses lignes dit : « ce livre porte cette étiquette ».

| Livre | Étiquette |
|---|---|
| Le fleuve | voyage |
| Le fleuve | jeunesse |
| Court | jeunesse |

```bash execute
fw generate resource Etiquette nom:text --module catalogue --label Etiquette=Étiquette --label etiquettes=Étiquettes
fw generate resource Classement livre:Livre etiquette:Etiquette --module catalogue --label etiquette=Étiquette
```

Donnez un vrai nom à la table du milieu : `Classement`, `Inscription`, `Participation`. Elle peut ainsi recevoir ses propres champs, comme une date.

La promesse à ajouter : pas deux fois la même étiquette sur le même livre. L'index unique porte cette fois sur **deux** colonnes.

```rust modifier modules/catalogue/src/adapters/persistence/classement.rs
-    vec![Box::new(CreateTable)]
+    vec![Box::new(CreateTable), Box::new(SansDoublon)]
 }
```

```rust modifier modules/catalogue/src/adapters/persistence/classement.rs
+/// Une étiquette se pose une seule fois sur un livre.
+struct SansDoublon;
+
+impl MigrationName for SansDoublon {
+    fn name(&self) -> &'static str {
+        "m20270106_100000_classement_sans_doublon"
+    }
+}
+
+#[async_trait]
+impl MigrationTrait for SansDoublon {
+    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
+        let mut index = Index::create();
+        index
+            .name("classement_sans_doublon")
+            .table(Alias::new(TABLE))
+            .col(Alias::new("livre_id"))
+            .col(Alias::new("etiquette_id"))
+            .unique();
+        manager.create_index(index).await
+    }
+
+    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
+        let mut index = Index::drop();
+        index
+            .name("classement_sans_doublon")
+            .table(Alias::new(TABLE));
+        manager.drop_index(index).await
+    }
+}
+
 struct CreateTable;
```

```bash execute
fw migrate
```

```bash serveur
fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue
for nom in voyage jeunesse; do
  curl -sf -o /dev/null -b ../moi.txt $A/etiquettes -H 'Content-Type: application/json' -d "{\"nom\":\"$nom\"}"
done
for lien in '"livre_id":1,"etiquette_id":1' '"livre_id":1,"etiquette_id":2' '"livre_id":2,"etiquette_id":2' '"livre_id":1,"etiquette_id":1'; do
  curl -s -o /dev/null -w '%{http_code} ' -b ../moi.txt $A/classements -H 'Content-Type: application/json' -d "{$lien}"
done
```

```text attendu
201 201 201 409
```

Le dernier est un doublon, donc refusé. Les deux questions trouvent leur réponse :

```bash requete
echo 'Étiquettes du livre 1 :'
curl -s -b ../moi.txt 'http://127.0.0.1:3000/api/v1/catalogue/classements?livre_id=1' | grep -o '"etiquette":"[^"]*"'
echo "Livres de l'étiquette 2 :"
curl -s -b ../moi.txt 'http://127.0.0.1:3000/api/v1/catalogue/classements?etiquette_id=2' | grep -o '"livre":"[^"]*"'
```

```text attendu
"etiquette":"voyage"
"etiquette":"jeunesse"
"livre":"Le fleuve"
"livre":"Court"
```

## Les tests s'en aperçoivent

`fw` avait écrit des tests pour ces ressources. Ils ne connaissaient pas vos promesses : deux d'entre eux donnent à une fiche les liens d'une autre. L'application refuse maintenant, et elle a raison. C'est au test de changer.

```rust modifier app/tests/catalogue_biographies_pages.rs
-    assert_eq!(app.submit(&url, fields).await.status, 303);
+    // Cette biographie garde son auteur : l'autre auteur a déjà la sienne.
+    let auteur = element["auteur_id"].to_string();
+    let changed = [("resume", "Exemple"), ("auteur_id", auteur.as_str())];
+    assert_eq!(app.submit(&url, &changed).await.status, 303);
```

```rust modifier app/tests/catalogue_classements_pages.rs
-    assert_eq!(app.submit(&url, fields).await.status, 303);
+    // Ce classement garde ses liens : les autres existent déjà.
+    let livre = element["livre_id"].to_string();
+    let etiquette = element["etiquette_id"].to_string();
+    let changed = [
+        ("livre_id", livre.as_str()),
+        ("etiquette_id", etiquette.as_str()),
+    ];
+    assert_eq!(app.submit(&url, &changed).await.status, 303);
```

Un test qui échoue pose toujours cette question : est-ce le code qui a tort, ou l'ancienne règle ?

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

Dès qu'une case contient une virgule, il manque sans doute une table.

## Exercice : trouver la relation

Pour chaque cas, dites la relation et la commande.

1. Un exemplaire abîmé du « Fleuve », puis un autre : un livre a plusieurs exemplaires.
2. Un atelier accueille plusieurs lecteurs, et un lecteur va à plusieurs ateliers.
3. Un lecteur possède une seule carte.

<details>
<summary>Voir la solution</summary>

| Cas | Relation | Commande |
|---|---|---|
| Exemplaires | Plusieurs vers un | `fw generate resource Exemplaire etat:text livre:Livre` |
| Ateliers | Plusieurs vers plusieurs | `fw generate resource Inscription atelier:Atelier lecteur:Lecteur`, plus un index unique sur les deux colonnes |
| Carte | Un vers un | `fw generate resource Carte numero:text lecteur:Lecteur`, plus un index unique sur `lecteur_id` |

Dans les trois cas, le lien se place du côté « plusieurs ». Pour la carte, on choisit le côté qui arrive après l'autre : le lecteur existe avant sa carte.

</details>

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
cargo test --quiet --test catalogue_biographies_pages --test catalogue_classements_pages
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Relier les auteurs, les livres et les étiquettes"
```

## À retenir

1. Le numéro se range du côté « plusieurs ».
2. Un vers un : un lien, plus un index unique.
3. Plusieurs vers plusieurs : une table du milieu, avec un vrai nom.
4. Une promesse importante se confie à la base.
