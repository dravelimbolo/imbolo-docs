+++
titre = "Migrations et données d'exemple"
resume = "Changer une table sans perdre une ligne, revenir en arrière, et remplir une base d'essai en une commande."
minutes = 40
+++

## Des travaux pendant que l'on habite

Votre application tourne et contient déjà des livres. On vous demande d'ajouter leur langue. Recréer la table effacerait tout.

> **Dans la vie.** On ne démolit pas une maison pour ajouter une prise. On fait des travaux, dans l'ordre, et on les note dans un carnet. Celui qui possède la même maison suit le même carnet et arrive au même résultat.

Une **migration** est une page de ce carnet. Elle a trois parties :

| Partie | Rôle |
|---|---|
| `name` | Son nom, qui commence par la date. Il ne sert qu'une fois |
| `up` | Les travaux |
| `down` | Comment les défaire |

```schema
Ce que fait fw migrate
Lire : la liste des migrations de chaque module
Comparer : la base dit celles déjà faites
Jouer : les autres, dans l'ordre de la liste
Noter : chacune est écrite dans la base, et ne sera plus rejouée
```

Chaque module a son propre carnet, une table nommée `fw_migrations_catalogue` par exemple. Un module peut donc partir avec le sien.

## Les commandes

| Commande | Effet |
|---|---|
| `fw migrate` | Joue les migrations en attente de tous les modules |
| `fw migrate status` | Montre leur état, sans rien changer |
| `fw migrate down --module catalogue` | Défait la dernière du module |
| `fw migrate down --module catalogue --steps 2` | Défait les deux dernières |
| `--yes` | Répond « oui » à la question, dans un script |

## Les travaux possibles

| Je veux | Dans `up` |
|---|---|
| Une table | `manager.create_table(…)` |
| Une colonne de plus | `manager.alter_table(…)` avec `add_column` |
| Retirer une colonne | `manager.alter_table(…)` avec `drop_column` |
| Renommer une colonne | `manager.alter_table(…)` avec `rename_column` |
| Une recherche plus rapide | `manager.create_index(…)` |
| Interdire les doublons | `manager.create_index(…)` avec `unique` |

Le type d'une colonne s'écrit avec `schema`. Le suffixe `_null` veut dire « peut rester vide » :

| Champ | Obligatoire | Facultatif |
|---|---|---|
| `text` | `schema::string("x")` | `schema::string_null("x")` |
| `int` | `schema::big_integer("x")` | `schema::big_integer_null("x")` |
| `bool` | `schema::boolean("x")` | `schema::boolean_null("x")` |
| `date` | `schema::date("x")` | `schema::date_null("x")` |
| `longtext` | `schema::text("x")` | `schema::text_null("x")` |
| `decimal` | `schema::big_integer("x")` | `schema::big_integer_null("x")` |
| `email`, `phone`, `slug`, `choice` | `schema::string("x")` | `schema::string_null("x")` |

## Ajouter un champ à une ressource

Ajoutons `langue` aux livres. Elle est facultative : pour les livres déjà rangés, personne ne la connaît encore.

On commence par la base :

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
-    vec![Box::new(CreateTable), Box::new(IndexTitre)]
+    vec![
+        Box::new(CreateTable),
+        Box::new(IndexTitre),
+        Box::new(AjouterLangue),
+    ]
 }
```

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
+struct AjouterLangue;
+
+impl MigrationName for AjouterLangue {
+    fn name(&self) -> &'static str {
+        "m20270107_090000_ajouter_langue"
+    }
+}
+
+#[async_trait]
+impl MigrationTrait for AjouterLangue {
+    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
+        let mut table = Table::alter();
+        table
+            .table(Alias::new(TABLE))
+            .add_column(schema::string_null("langue"));
+        manager.alter_table(table).await
+    }
+
+    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
+        let mut table = Table::alter();
+        table
+            .table(Alias::new(TABLE))
+            .drop_column(Alias::new("langue"));
+        manager.alter_table(table).await
+    }
+}
+
 struct IndexTitre;
```

Lisons cette migration :

| Morceau | Rôle |
|---|---|
| `struct AjouterLangue;` | Une page du carnet. Elle ne contient rien, elle porte un nom |
| `fn name` | Le nom inscrit dans la base. La date au début garde les pages dans l'ordre |
| `async fn up` | Les travaux : dans la table des livres, ajouter la colonne `langue` |
| `string_null` | Texte qui peut rester vide : les anciens livres n'ont pas de langue |
| `async fn down` | Le contraire exact : retirer la colonne |
| `Box::new(AjouterLangue)` dans la liste | Sans cette ligne, la page existe mais personne ne la lit |

Dans le même fichier, le champ entre dans la ligne lue, dans la conversion et dans la ligne écrite :

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
     pub auteur_id: i64,
+    pub langue: Option<String>,
 }
```

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
                 auteur_id: row.auteur_id,
+                langue: row.langue,
             },
```

```rust modifier modules/catalogue/src/adapters/persistence/livre.rs
         auteur_id: Set(content.auteur_id),
+        langue: Set(content.langue),
         ..Default::default()
```

Puis le métier, avec sa règle de longueur :

```rust modifier modules/catalogue/src/domain/livre.rs
     pub auteur_id: i64,
+    pub langue: Option<String>,
 }
```

```rust modifier modules/catalogue/src/domain/livre.rs
         let mut check = imbolo_runtime::rule::Check::new();
+        check.text("langue", self.langue.as_deref()).maximum(255);
```

L'API, dans la réponse, dans la demande et dans leurs conversions :

```rust modifier modules/catalogue/src/adapters/http/livre.rs
     auteur: Option<String>,
+    langue: Option<String>,
 }
```

```rust modifier modules/catalogue/src/adapters/http/livre.rs
     auteur_id: i64,
+    langue: Option<String>,
 }
```

```rust modifier modules/catalogue/src/adapters/http/livre.rs
             auteur: links.auteur,
+            langue: content.langue,
         }
```

```rust modifier modules/catalogue/src/adapters/http/livre.rs
             auteur_id: request.auteur_id,
+            langue: request.langue,
         }
```

Les pages, enfin. `fill` prépare le formulaire de modification :

```rust modifier modules/catalogue/src/adapters/http/livre_pages.rs
         ("auteur_id", content.auteur_id.to_string()),
+        ("langue", content.langue.unwrap_or_default()),
     ])
```

```html modifier modules/catalogue/templates/livre/formulaire.html
   {% call ui::choix(form, "auteur_id", frame.t("Auteur"), choices.auteur_id) %}{% endcall %}
+  {% call ui::champ(form, "langue", frame.t("Langue"), requis=false) %}{% endcall %}
```

```html modifier modules/catalogue/templates/livre/liste.html
       <th scope="col">{{ frame.t("Auteur") }}</th>
+      <th scope="col">{{ frame.t("Langue") }}</th>
```

```html modifier modules/catalogue/templates/livre/liste.html
       <td>{{ frame.shown(item.links.auteur) }}</td>
+      <td>{{ frame.shown(item.content.langue) }}</td>
```

Il reste deux livres fabriqués dans les tests. La compilation vous les montre du doigt :

```rust modifier modules/catalogue/src/domain/livre.rs
             auteur_id: 1,
+            langue: None,
         };
```

```rust modifier modules/catalogue/src/application/livre.rs
             auteur_id: 42,
+            langue: None,
         }
```

Le modèle compare aussi l'ancienne et la nouvelle fiche, pour dire au [journal](/notions/administration/) quels champs ont changé. Il refuse de compiler tant qu'un champ manque :

```rust modifier modules/catalogue/src/domain/livre.rs
             auteur_id: _,
+            langue: _,
         } = self;
```

```rust modifier modules/catalogue/src/domain/livre.rs
             ("auteur_id", self.auteur_id != after.auteur_id),
+            ("langue", self.langue != after.langue),
         ])
```

Le test de l'API compare la réponse entière. Elle a un champ de plus :

```rust modifier app/tests/catalogue_livres.rs
     expected["auteur"] = json!("Exemple");
+    expected["langue"] = json!(null);
```

Un seul oubli reste silencieux : les gabarits. Rust ne sait pas que vous vouliez montrer la langue. Relisez toujours la page.

```bash execute
fw migrate status
```

```text attendu
en attente  m20270107_090000_ajouter_langue
```

```bash execute
fw migrate
```

```text attendu
catalogue : 1 migration(s) appliquée(s)
```

```bash serveur
fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue/livres
curl -s -b ../moi.txt $A/1; echo
curl -s -b ../moi.txt -X PUT $A/1 -H 'Content-Type: application/json' \
  -d '{"titre":"Le fleuve","pages":320,"disponible":true,"auteur_id":1,"langue":"lingala"}'
```

```text attendu
"langue":null
"langue":"lingala"
```

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/catalogue/pages/livres | grep lingala
curl -sf -b ../moi.txt http://127.0.0.1:3000/catalogue/pages/livres/1 | grep 'value="lingala"'
-->

Le livre était là avant, et il y est toujours. Sa langue est restée vide jusqu'à ce que vous la donniez.

## Et un champ obligatoire ?

Une colonne obligatoire pose une question : que mettre dans les livres déjà rangés ? Il faut une valeur de départ, sinon la base refuse.

```rust
.add_column(schema::string("langue").default("français"))
```

Cette valeur doit être **vraie** pour toutes les anciennes lignes. Si elle ne l'est pas, gardez un champ facultatif.

## Revenir en arrière

```bash execute
fw migrate down --module catalogue --steps 1 --yes
fw migrate status
```

```text attendu
en attente
```

La dernière migration **de la liste** est défaite : ici celle des sélections, écrite à la fin du module, et non celle de la langue.

```bash execute
fw migrate
```

> **Dans la vie.** Retirer une étagère fait tomber ce qui était dessus. Défaire « ajouter une colonne » efface son contenu, pour toujours.

`down` sert sur votre machine, quand vous venez d'écrire une migration et qu'elle ne vous plaît pas. En ligne, on préfère avancer : une nouvelle migration corrige la précédente.

## Remplir une base d'essai

Deux livres ne suffisent pas pour juger une liste ou une recherche. `fw` écrit des exemples :

```bash execute
fw generate demo catalogue
```

Le fichier `modules/catalogue/src/demo.rs` est à vous. Il ajoute 25 éléments de chaque ressource, en passant par le service : un exemple qui casse une règle est refusé comme les autres. Il a même vu votre nouveau champ, mais « Langue 1 » ne ressemble à rien. Mettons de vraies langues :

```rust modifier modules/catalogue/src/demo.rs
-        langue: Some(format!("Langue {number}")),
+        langue: Some(if number % 3 == 0 { "lingala" } else { "français" }.to_owned()),
```

`fw demo` ne touche jamais un module qui contient déjà quelque chose. Vos vrais livres sont donc à l'abri, mais les exemples n'y entreront pas. Prenons une base à part, dans un dossier voisin :

```bash execute
mkdir ../essai
cp auth.sqlite* ../essai/
export FW_DATA_DIR=../essai
fw migrate
fw demo --yes
```

```text attendu
catalogue : exemples ajoutés
```

`FW_DATA_DIR` dit où sont les fichiers SQLite. La copie de `auth.sqlite` garde votre compte dans la base d'essai.

```bash serveur
FW_DATA_DIR=../essai fw serve
```

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/catalogue/pages/livres | grep 'Livre 20<'
-->

Ouvrez `http://127.0.0.1:3000/catalogue/pages/livres` : la liste a deux pages. Pour revenir à vos livres, relancez `fw serve` sans `FW_DATA_DIR`.

## L'erreur classique : corriger une migration déjà jouée

Vous avez écrit `lange` au lieu de `langue`. Vous corrigez le mot dans la migration, vous relancez `fw migrate`, et rien ne change. C'est normal : son nom est déjà dans le carnet.

| Situation | Que faire |
|---|---|
| Elle n'a tourné que chez vous | `fw migrate down`, corriger, `fw migrate` |
| Un collègue ou le serveur l'a jouée | Une nouvelle migration, avec `rename_column` |

## Exercice : le pays de l'auteur

Écrivez la fonction `up` d'une migration qui ajoute un pays, facultatif, aux auteurs. Puis dites, dans l'ordre, les autres fichiers à changer.

<details>
<summary>Voir la solution</summary>

```rust
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    let mut table = Table::alter();
    table
        .table(Alias::new(TABLE))
        .add_column(schema::string_null("pays"));
    manager.alter_table(table).await
}
```

1. `adapters/persistence/auteur.rs` : la migration, `Model`, la conversion et `row`.
2. `domain/auteur.rs` : `AuteurContent` et sa règle de longueur.
3. `adapters/http/auteur.rs` : la réponse, la demande et leurs conversions.
4. `adapters/http/auteur_pages.rs` et les deux gabarits.
5. `demo.rs` et les tests qui fabriquent un auteur.

</details>

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
cargo test --quiet --test catalogue_livres
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Ajouter la langue des livres et des exemples"
```

## À retenir

1. Une migration est une page de carnet, jouée une seule fois.
2. Une colonne ajoutée est facultative, ou a une valeur de départ vraie.
3. Jouée ailleurs, elle ne se corrige plus : on en écrit une autre.
4. `FW_DATA_DIR` permet d'essayer sans toucher à ses données.
