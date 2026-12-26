+++
titre = "Le repository"
resume = "Séparer ce que le métier demande de la façon dont la base répond, puis ajouter sa propre question."
minutes = 35
+++

## Le magasinier et son bon de commande

> **Dans la vie.** Le chef écrit sur un bon : « il me faut des tomates ». Le magasinier va les chercher à la cave, au marché ou au congélateur. Le chef ne descend jamais. Et si l'on change de fournisseur, sa recette reste la même.

Le **repository**, en français « dépôt », est ce magasinier. C'est la seule pièce qui parle à la base de données.

```schema
Vous êtes ici : juste avant la base
Le service : décide ce qu'il faut lire ou écrire
Le repository : le lit ou l'écrit
La base : garde les données quand l'application s'arrête
```

## Son rôle

```schema
Ce que fait un repository
Recevoir : une demande du métier, comme « l'auteur 12 »
Traduire : en requête pour la base
Exécuter : attendre la réponse
Traduire encore : une ligne de table redevient un auteur
```

| C'est son travail | Ce n'est pas son travail |
|---|---|
| Écrire et lire des lignes | Décider si l'on a le droit d'écrire |
| Trier, filtrer, compter | Dire qu'une absence est une erreur |
| Cacher le détail d'une panne | Choisir ce que voit le visiteur |

## Deux morceaux : la demande et la réponse

C'est le point le plus important de cette leçon. Un repository est coupé en deux.

```schema
Le trait et son adaptateur
Le service : ne connaît que le trait
Le trait AuteurRepository : la liste des demandes possibles
DatabaseAuteurRepository : y répond avec une vraie base
MockAuteurRepository : y répond de mémoire, dans les tests
```

**La demande** est un trait, dans `application/auteur.rs`. C'est le bon de commande :

```rust
#[async_trait]
pub trait AuteurRepository: Send + Sync {
    async fn find(&self, id: i64) -> imbolo_runtime::Result<Option<Auteur>>;
    async fn insert(&self, content: AuteurContent) -> imbolo_runtime::Result<Auteur>;
    // …
}
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `trait` | Une liste de capacités, sans dire comment elles sont réalisées |
| `#[async_trait]` | Permet des fonctions `async` dans un trait partagé |
| `Send + Sync` | Plusieurs visiteurs peuvent s'en servir en même temps |
| `Option<Auteur>` | Un auteur, ou personne. Ne rien trouver n'est pas une panne |
| `Result<…>` | La base peut être arrêtée |

Une ligne se termine par `;` : il n'y a pas de code ici, seulement une promesse.

**La réponse** est dans `adapters/persistence/auteur.rs`. C'est le magasinier au travail :

```rust
struct DatabaseAuteurRepository {
    database: DatabaseConnection,
}

#[async_trait]
impl AuteurRepository for DatabaseAuteurRepository {
    async fn find(&self, id: i64) -> imbolo_runtime::Result<Option<Auteur>> {
        let found = Entity::find_by_id(id).one(&self.database).await;
        Ok(found.map_err(|e| imbolo_data::error(&e))?.map(Into::into))
    }
    // …
}
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `impl AuteurRepository for …` | « Voici comment je tiens la promesse » |
| `Entity::find_by_id(id)` | Prépare la requête « la ligne qui porte ce numéro » |
| `.one(&self.database).await` | L'envoie et attend une ligne au plus |
| `.map_err(…)` | En cas de panne, écrit le détail dans le journal et rend une erreur sans secret |
| `.map(Into::into)` | S'il y a une ligne, la transforme en `Auteur` |

## Pourquoi c'est important

| Besoin | Sans repository | Avec un repository |
|---|---|---|
| Tester une règle | Il faut une base | Un faux stockage suffit |
| Passer de SQLite à PostgreSQL | Relire tout le code | Le métier ne bouge pas |
| Retrouver une requête lente | Chercher partout | Un seul dossier |

`fw check` protège cette séparation. Une requête écrite dans `application` est refusée.

## Les gestes déjà écrits

| Fonction | Demande | Rend |
|---|---|---|
| `list` | Une page d'auteurs, triée et filtrée | `Vec<Auteur>`, peut-être vide |
| `count` | Combien répondent aux critères | `u64` |
| `find` | Un auteur par son numéro | `Option<Auteur>` |
| `insert` | En ajouter un | L'auteur, avec le numéro choisi par la base |
| `update` | Le remplacer | `Option<Auteur>` : `None` s'il n'existe pas |
| `delete` | Le retirer | `bool` : `false` s'il n'existait pas |

## Ajouter votre question

La bibliothécaire veut la liste des fiches à compléter : les auteurs sans date de naissance. Aucun geste existant ne répond. On suit toujours le même chemin, de l'intérieur vers l'extérieur :

```schema
Cinq gestes pour une nouvelle question
Le trait : écrire la demande
L'adaptateur : écrire la requête
Le faux stockage : y répondre aussi
Le service : ouvrir un cas d'usage
Le contrôleur et sa route : le rendre accessible
```

**1. La demande.** Une ligne dans le trait :

```rust modifier modules/catalogue/src/application/auteur.rs
     /// Rend `false` si l'élément n'existe pas.
     async fn delete(&self, id: i64) -> imbolo_runtime::Result<bool>;
+    /// Auteurs sans date de naissance, au plus `nombre`.
+    async fn a_completer(&self, nombre: u64) -> imbolo_runtime::Result<Vec<Auteur>>;
```

Si vous compilez maintenant, Rust vous arrête : la promesse a changé, et deux adaptateurs ne la tiennent plus. C'est une bonne nouvelle, il vous dit exactement où aller.

**2. La requête :**

```rust modifier modules/catalogue/src/adapters/persistence/auteur.rs
+    async fn a_completer(&self, nombre: u64) -> imbolo_runtime::Result<Vec<Auteur>> {
+        let rows = Entity::find()
+            .filter(Column::Naissance.is_null())
+            .limit(nombre)
+            .all(&self.database)
+            .await
+            .map_err(|e| imbolo_data::error(&e))?;
+        Ok(rows.into_iter().map(Into::into).collect())
+    }
+
     async fn delete(&self, id: i64) -> imbolo_runtime::Result<bool> {
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `Entity::find()` | « Dans la table des auteurs » |
| `.filter(Column::Naissance.is_null())` | « ceux dont la case naissance est vide » |
| `.limit(nombre)` | « pas plus que ce nombre » |
| `.all(…)` | « donne-moi toutes ces lignes » |
| `rows.into_iter().map(Into::into).collect()` | Transforme chaque ligne en auteur, et les range dans une liste |

**3. Le faux stockage**, dans les tests du même fichier que le trait :

```rust modifier modules/catalogue/src/application/auteur.rs
+        async fn a_completer(&self, _nombre: u64) -> Result<Vec<Auteur>> {
+            let rows = self.rows.lock().unwrap();
+            let sans_date = rows.iter().filter(|(_, fiche)| fiche.naissance.is_none());
+            let auteurs = sans_date.map(|(id, fiche)| Auteur {
+                id: *id,
+                content: fiche.clone(),
+            });
+            Ok(auteurs.collect())
+        }
+
         async fn delete(&self, id: i64) -> Result<bool> {
```

**4. Le cas d'usage.** Le service protège la base contre une demande démesurée :

```rust modifier modules/catalogue/src/application/auteur.rs
+    /// Fiches sans date de naissance, au plus `nombre`.
+    pub async fn a_completer(&self, nombre: u64) -> Result<Vec<Auteur>> {
+        let nombre = nombre.clamp(1, MAXIMUM_PAGE_SIZE);
+        self.repository.a_completer(nombre).await
+    }
+
     pub async fn create(&self, content: AuteurContent) -> Result<Auteur> {
```

`clamp(1, 100)` garde un nombre entre ces deux bornes : 0 devient 1, et 5 000 devient 100.

**5. Le contrôleur et sa route.** Les deux prochaines leçons les expliquent. Pour l'instant, retenez qu'ils ouvrent une porte vers le service :

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
+async fn a_completer(State(service): Service) -> Result<Json<Vec<AuteurResponse>>> {
+    let auteurs = service.a_completer(20).await?;
+    Ok(Json(auteurs.into_iter().map(Into::into).collect()))
+}
+
 async fn create(
```

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
+        .get("/a-completer", READ, a_completer)
+        .summary("Auteurs : fiches à compléter")
+        .returns_list::<AuteurResponse>(StatusCode::OK)
         .get("/{id}", READ, find)
```

### Une clé pour entrer

Personne ne lit les auteurs sans compte. Créez le vôtre, celui de l'administrateur :

```bash execute
echo 'un-essai-sur-ma-machine' | fw superuser --email moi@example.org
```

Sans la partie `echo … |`, la commande demande le mot de passe au clavier, sans l'afficher. C'est ainsi qu'il faut faire pour un vrai compte.

```bash serveur
fw serve
```

Ouvrons une session, puis ajoutons deux auteurs, dont un sans date :

```bash requete
curl -s -o /dev/null -c ../moi.txt http://127.0.0.1:3000/api/v1/auth/connexion \
  -H 'Content-Type: application/json' -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
A=http://127.0.0.1:3000/api/v1/catalogue/auteurs
for fiche in '"Aya Mba","naissance":"1970-03-08"' '"Koffi Ela","naissance":null'; do
  curl -s -o /dev/null -b ../moi.txt $A -H 'Content-Type: application/json' -d "{\"nom\":$fiche}"
done
curl -s -b ../moi.txt $A/a-completer
```

```text attendu
[{"id":2,"nom":"Koffi Ela","naissance":null}]
```

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/catalogue/pages/auteurs/1/fiche | grep '<dd>20</dd>'
-->

Aya Mba n'apparaît pas : sa fiche est complète.

`-c` range la preuve de connexion dans le fichier `../moi.txt`, et `-b` la montre à chaque demande. Les leçons suivantes s'en servent aussi.

<!-- verifier
curl -sf -o /dev/null -b ../moi.txt -X DELETE http://127.0.0.1:3000/api/v1/catalogue/auteurs/2
-->

## Vide, absent ou en panne

Trois réponses que les débutants confondent :

| Réponse | Sens | Dans la vie |
|---|---|---|
| `Ok(vec![])` | J'ai cherché, la liste est vide | L'étagère est vide |
| `Ok(None)` | J'ai cherché, ce numéro n'existe pas | Ce livre n'est pas au catalogue |
| `Err(…)` | Je n'ai pas pu chercher | La réserve est fermée à clé |

Seul le troisième cas est une panne. Le service décide du sens des deux premiers.

## Et l'ORM, dans tout cela ?

Le repository est **l'endroit**, l'ORM est **l'outil**. `Entity`, `Column` et `Model` viennent de SeaORM et ne sortent pas de ce dossier. La leçon [L'ORM et la base de données](/notions/orm/) détaille toutes les requêtes possibles.

## L'erreur classique : trier en Rust

```rust
// À éviter
let tous = self.repository.list(&AuteurSearch::default(), 0, u64::MAX).await?;
let sans_date = tous.into_iter().filter(|auteur| auteur.content.naissance.is_none());
```

Avec dix auteurs, rien ne se voit. Avec cent mille, l'application les lit tous pour en garder trois. La base sait filtrer, trier et compter : demandez-lui le résultat, pas le tas.

> **Dans la vie.** On demande au magasinier trois tomates mûres. On ne fait pas monter tout le stock en cuisine pour les choisir.

## Exercice : les plus âgés

On veut les cinq auteurs les plus âgés. Écrivez la ligne du trait, puis la requête. Un auteur sans date ne compte pas.

<details>
<summary>Voir la solution</summary>

```rust
async fn plus_ages(&self, nombre: u64) -> imbolo_runtime::Result<Vec<Auteur>>;
```

```rust
let rows = Entity::find()
    .filter(Column::Naissance.is_not_null())
    .order_by_asc(Column::Naissance)
    .limit(nombre)
    .all(&self.database)
    .await
    .map_err(|e| imbolo_data::error(&e))?;
```

Le plus âgé a la date la plus ancienne : on trie donc du plus petit au plus grand, avec `asc`. Il faut aussi importer `QueryOrder`, que Rust réclame par son nom.

</details>

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Lister les fiches à compléter"
```

## À retenir

1. Le trait est la demande, l'adaptateur est la réponse.
2. Le service ne connaît que le trait : on peut changer de base ou en simuler une.
3. Vide, absent et en panne sont trois réponses différentes.
4. La base filtre et trie, pas Rust.
