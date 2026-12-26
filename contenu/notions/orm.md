+++
titre = "L'ORM et la base de données"
resume = "Lire, ajouter, modifier et supprimer des lignes en Rust, puis écrire sa propre requête et changer une table."
minutes = 45
+++

## Un traducteur entre deux mondes

Une base de données range des **tables** : des lignes et des colonnes. Elle parle SQL. Rust manipule des **structures**. Un **ORM** traduit de l'un à l'autre.

> **Dans la vie.** Vous commandez au restaurant dans un pays dont vous ne parlez pas la langue. L'interprète transmet, puis vous rapporte la réponse. Vous dites toujours ce que vous voulez : il ne choisit pas le plat à votre place.

| Dans la base | En Rust |
|---|---|
| Une table | Une `Entity` |
| Une colonne | Une valeur de `Column` |
| Une ligne lue | Un `Model` |
| Une ligne à écrire | Un `ActiveModel` |

Les trois lettres veulent dire *Object-Relational Mapping*, « correspondance entre objets et tables ». Celui d'Imbolo est **SeaORM**. Le même code marche avec SQLite, PostgreSQL et MySQL.

## Où est-il ?

Dans un seul dossier, `adapters/persistence`. Ouvrez `livre.rs` :

```rust
#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "catalogue_livres")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub titre: String,
    pub pages: i64,
    pub disponible: bool,
    pub auteur_id: i64,
}
```

`DeriveEntityModel` lit cette structure et fabrique `Entity`, `Column` et `ActiveModel`. `primary_key` désigne la colonne qui identifie une ligne, comme le numéro d'une carte.

Le métier ne connaît pas ce fichier. Il connaît un trait, `LivreRepository`, qui dit seulement « on peut lister, trouver, ajouter ».

```schema
Qui parle à qui
Le service : « enregistre ce livre »
Le trait LivreRepository : la liste des demandes possibles
Son adaptateur : y répond avec SeaORM
SeaORM : écrit le SQL
La base : garde les lignes
```

Dans le code, cet adaptateur s'appelle `DatabaseLivreRepository`.

## Les quatre gestes

| Geste | Avec SeaORM | SQL envoyé |
|---|---|---|
| Lire une ligne | `Entity::find_by_id(1).one(&base).await` | `SELECT … WHERE id = 1` |
| Lire plusieurs lignes | `Entity::find().all(&base).await` | `SELECT …` |
| Ajouter | `row(content).insert(&base).await` | `INSERT INTO …` |
| Modifier | `row.update(&base).await` | `UPDATE … WHERE id = …` |
| Supprimer | `Entity::delete_by_id(1).exec(&base).await` | `DELETE … WHERE id = 1` |

`one` rend une `Option` : la ligne existe, ou non. `all` rend une liste, peut-être vide.

Pour écrire, chaque colonne dit si elle change :

```rust
ActiveModel {
    titre: Set(content.titre),
    pages: Set(content.pages),
    ..Default::default()
}
```

`Set` veut dire « écris cette valeur ». Le reste n'est pas envoyé. C'est ainsi que la base choisit elle-même l'`id` d'une nouvelle ligne.

## Préciser une lecture

| Je veux | J'écris |
|---|---|
| Filtrer | `.filter(Column::Disponible.eq(true))` |
| Différent, plus grand, plus petit | `.ne(…)`, `.gt(…)`, `.gte(…)`, `.lt(…)`, `.lte(…)` |
| Entre deux valeurs | `.between(100, 300)` |
| Dans une liste | `.is_in([1, 2, 3])` |
| Contient un texte | `.contains("fleuve")` |
| Vide ou non | `.is_null()`, `.is_not_null()` |
| Trier | `.order_by_asc(Column::Titre)`, `.order_by_desc(…)` |
| Limiter | `.limit(20)`, `.offset(40)` |
| Compter | `.count(&base)` |

Plusieurs `.filter` se cumulent. Les valeurs voyagent **à part** du SQL : un titre comme `'; DROP TABLE` reste un simple texte. Cette attaque s'appelle l'**injection SQL**, et l'ORM la ferme.

## Votre propre requête

La bibliothèque veut afficher les livres disponibles les plus longs, pour les vacances. Suivons le trajet, de l'intérieur vers l'extérieur.

La demande, dans le trait :

```rust modifier modules/catalogue/src/application/livre.rs
     /// Rend `false` si l'élément n'existe pas.
     async fn delete(&self, id: i64) -> imbolo_runtime::Result<bool>;
+    /// Livres disponibles, du plus long au plus court.
+    async fn plus_longs(&self, nombre: u64) -> imbolo_runtime::Result<Vec<Livre>>;
```

Le service, qui protège contre une demande démesurée :

```rust modifier modules/catalogue/src/application/livre.rs
+    /// Livres disponibles, du plus long au plus court.
+    pub async fn plus_longs(&self, nombre: u64) -> Result<Vec<Livre>> {
+        let nombre = nombre.clamp(1, MAXIMUM_PAGE_SIZE);
+        self.repository.plus_longs(nombre).await
+    }
+
     /// Refuse un lien vers un élément absent.
```

La vraie requête :

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
-    self, ActiveValue::Set, DatabaseConnection, PaginatorTrait, QuerySelect, QueryTrait,
-    entity::prelude::*,
+    self, ActiveValue::Set, DatabaseConnection, PaginatorTrait, QueryOrder, QuerySelect,
+    QueryTrait, entity::prelude::*,
```

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
+    async fn plus_longs(&self, nombre: u64) -> imbolo_runtime::Result<Vec<Livre>> {
+        let rows = Entity::find()
+            .filter(Column::Disponible.eq(true))
+            .order_by_desc(Column::Pages)
+            .limit(nombre)
+            .all(&self.database)
+            .await
+            .map_err(|e| imbolo_data::error(&e))?;
+        self.complete(rows).await
+    }
+
     async fn delete(&self, id: i64) -> imbolo_runtime::Result<bool> {
```

`complete` ajoute le nom des auteurs. `imbolo_data::error` garde le détail d'une panne dans le journal.

Enfin l'adresse :

```rust modifier modules/catalogue/src/adapters/http/livre.rs
+        .get("/plus-longs", READ, plus_longs)
+        .summary("Livres disponibles les plus longs")
+        .returns_list::<LivreResponse>(StatusCode::OK)
         .get("/choix/auteur_id", READ, auteur_choices)
```

```rust modifier modules/catalogue/src/adapters/http/livre.rs
+async fn plus_longs(State(service): Service) -> Result<Json<Vec<LivreResponse>>> {
+    let livres = service.plus_longs(3).await?;
+    Ok(Json(livres.into_iter().map(Into::into).collect()))
+}
+
 async fn auteur_choices(
```

Les tests du service emploient un faux stockage. Il doit répondre aussi à la nouvelle demande :

```rust modifier modules/catalogue/src/application/livre.rs
+        async fn plus_longs(&self, _nombre: u64) -> Result<Vec<Livre>> {
+            Ok(Vec::new())
+        }
+
         async fn delete(&self, id: i64) -> Result<bool> {
```

```bash serveur
fw serve
```

```bash requete
for livre in '"Court","pages":40,"disponible":true' '"Rare","pages":900,"disponible":false'; do
  curl -sf -o /dev/null -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres \
    -H 'Content-Type: application/json' -d "{\"titre\":$livre,\"auteur_id\":1}"
done
curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres/plus-longs
```

```text attendu
[{"id":1,"titre":"Le fleuve","pages":320
"titre":"Court"
```

<!-- verifier
! curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/livres/plus-longs | grep Rare
-->

« Rare » a 900 pages, mais il n'est pas disponible : la base l'a écarté.

## Changer une table : la migration

Les titres sont souvent cherchés. Un **index** accélère cette recherche.

> **Dans la vie.** L'index à la fin d'un livre évite de tourner toutes les pages pour trouver un mot.

Une table ne se change pas à la main. On écrit une **migration** : une consigne numérotée, jouée une seule fois sur chaque machine.

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
-    vec![Box::new(CreateTable)]
+    vec![Box::new(CreateTable), Box::new(IndexTitre)]
 }
```

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
+struct IndexTitre;
+
+impl MigrationName for IndexTitre {
+    fn name(&self) -> &'static str {
+        "m20270105_090000_index_titre"
+    }
+}
+
+#[async_trait]
+impl MigrationTrait for IndexTitre {
+    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
+        let mut index = Index::create();
+        index
+            .name("idx_catalogue_livres_titre")
+            .table(Alias::new(TABLE))
+            .col(Alias::new("titre"));
+        manager.create_index(index).await
+    }
+
+    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
+        let mut index = Index::drop();
+        index
+            .name("idx_catalogue_livres_titre")
+            .table(Alias::new(TABLE));
+        manager.drop_index(index).await
+    }
+}
+
 struct CreateTable;
```

| Morceau | Ce qu'il fait |
|---|---|
| `struct IndexTitre` | La consigne. Elle n'a pas de données |
| `MigrationName` | Son nom, noté dans la base une fois la consigne jouée |
| `async fn up` | Ce qu'il faut faire |
| `async fn down` | Comment le défaire |
| `Index::create()` | Prépare un index, sans le créer encore |
| `.table(…)` et `.col(…)` | Sur quelle table, pour quelle colonne |
| `manager.create_index(index)` | Le crée pour de vrai |
| `vec![…, Box::new(IndexTitre)]` | La liste, dans l'ordre. On ajoute toujours **à la fin** |

`up` avance, `down` revient. Le nom commence par la date, pour garder l'ordre.

```bash execute
fw migrate
fw migrate status
```

```text attendu
index_titre
```

Une migration déjà jouée ailleurs ne se modifie plus : la machine de votre collègue ne la relira pas. On en ajoute une nouvelle.

## L'erreur classique : une requête par ligne

Pour afficher vingt livres avec leur auteur, on est tenté d'écrire une boucle qui cherche chaque auteur. Cela fait 21 requêtes. Avec mille livres, la page met plusieurs secondes.

> **Dans la vie.** On ne retourne pas au supermarché pour chaque œuf. On fait une liste.

Ce défaut s'appelle **N+1**. `complete` l'évite : il réunit les numéros des auteurs, puis les demande tous **en une fois**. Faites pareil dans vos requêtes, avec `is_in`.

## Et le SQL ?

Un ORM ne remplace pas toute connaissance du SQL. Pour un rapport compliqué, une requête écrite à la main est parfois plus claire. SeaORM l'accepte, dans le même dossier et toujours avec des valeurs à part. Commencez par l'ORM, et mesurez avant de changer.

## Et sans tables ? MongoDB

Toutes les données ne tiennent pas dans des colonnes. **MongoDB** range des **documents** : chaque élément est une fiche complète, et deux fiches peuvent avoir des champs différents.

> **Dans la vie.** Une table ressemble à un registre : les mêmes colonnes pour tous, tracées à la règle. Une collection ressemble à une boîte de fiches cartonnées : chacune porte ce qu'elle a à dire, et la case vide n'existe pas.

| | Base SQL | MongoDB |
|---|---|---|
| On range dans | Une table | Une collection |
| Un élément est | Une ligne | Un document |
| Une valeur absente | Une case vide | Rien n'est écrit |
| Relier deux éléments | Oui, la base vérifie le lien | Pas avec `fw` pour l'instant |
| Convient à | Comptes, livres, commandes | Relevés, mesures, journaux |

Le choix se fait pour un module entier, à sa création :

```bash
fw generate resource Releve capteur:text valeur:decimal prise:datetime --module releves --database mongodb
```

```schema
Ce qui change, et ce qui ne change pas
Le métier et le service : identiques
Le trait ReleveRepository : identique
L'adaptateur : écrit pour MongoDB
L'API, les pages, l'administration : identiques
```

C'est tout l'intérêt du trait : derrière le comptoir, on a remplacé le registre par une boîte de fiches, et personne dans la salle ne l'a remarqué.

Il faut un serveur MongoDB et son adresse, dans `FW_RELEVES_DATABASE_URL`. Les comptes restent en SQL, dans leur propre module. En cas de doute, choisissez SQL : les liens, les fichiers joints et les événements en ont besoin.

La suite se trouve dans la [documentation d'Imbolo]({{imbolo}}/blob/{{revision}}/docs/base-de-donnees.md#un-module-dans-mongodb).

## Exercice : les livres courts

Ajoutez `courts` au trait et au stockage : les livres de moins de 100 pages, du plus court au plus long, au nombre de trois. Écrivez seulement la requête.

<details>
<summary>Voir la solution</summary>

```rust
let rows = Entity::find()
    .filter(Column::Pages.lt(100))
    .order_by_asc(Column::Pages)
    .limit(3)
    .all(&self.database)
    .await
    .map_err(|e| imbolo_data::error(&e))?;
```

On filtre, on trie, on limite, dans cet ordre. C'est la base qui travaille : trier en Rust après avoir tout lu donnerait le même résultat, mille fois plus lentement.

</details>

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Montrer les livres les plus longs"
```

## À retenir

1. `Entity` est la table, `Model` une ligne lue, `ActiveModel` une ligne à écrire.
2. L'ORM reste dans `persistence`, le métier ne le voit pas.
3. Une migration jouée ne se modifie plus, on en ajoute une autre.
4. Une page, quelques requêtes : jamais une par ligne.
5. SQL par défaut ; MongoDB se choisit pour un module, et seul l'adaptateur change.
