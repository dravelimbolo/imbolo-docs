+++
titre = "Toutes les pièces ensemble"
resume = "Suivre une demande de la route à la base, puis écrire une action complète en plaçant chaque ligne dans la bonne pièce."
minutes = 35
+++

## Du puzzle à l'image

Vous connaissez maintenant chaque pièce. Regardons-les travailler ensemble.

> **Dans la vie.** Au restaurant, le portier vous laisse entrer. Le serveur note la commande et rapporte l'assiette. Le chef décide comment préparer le plat. Le magasinier va chercher les ingrédients. Le chef ne court pas à la cave, et le magasinier ne parle pas aux clients.

```schema
L'aller : de l'adresse à la base
La route : le portier vérifie l'adresse et le droit
Le contrôleur : le serveur lit la demande
Le service : le chef applique les règles
Le repository : le magasinier va chercher
La base : la réserve
```

```schema
Le retour : de la base à l'écran
La base : une ligne, ou rien
Le repository : un auteur, ou `None`
Le service : l'auteur, ou une erreur « introuvable »
Le contrôleur : du JSON, ou une page
Le navigateur : 200 et la fiche, ou 404
```

| Pièce | Question | Fichier | Leçon |
|---|---|---|---|
| Le modèle | Qu'est-ce qu'un auteur ? | `domain/auteur.rs` | [Le modèle](/notions/modele/) |
| Le repository | Où est-il rangé ? | `application` et `adapters/persistence` | [Le repository](/notions/repository/) |
| Le service | A-t-on le droit, et dans quel ordre ? | `application/auteur.rs` | [Le service](/notions/service/) |
| Le contrôleur | Qu'a-t-on demandé, que répondre ? | `adapters/http/auteur.rs` | [Le contrôleur](/notions/controleur/) |
| La route | À quelle adresse, et pour qui ? | `routes()`, même fichier | [Les routes](/notions/routes/) |

## Une seule demande, cinq morceaux de code

Suivons `GET /api/v1/catalogue/auteurs/1`. Voici les lignes traversées, dans l'ordre :

```rust
// 1. La route : une adresse, une règle, une fonction.
.get("/{id}", READ, find)

// 2. Le contrôleur : prendre le numéro, demander, répondre en JSON.
async fn find(State(service): Service, Path(id): Path<i64>) -> Result<Json<AuteurResponse>> {
    Ok(Json(service.find(id).await?.into()))
}

// 3. Le service : une absence est une erreur.
pub async fn find(&self, id: i64) -> Result<Auteur> {
    self.repository.find(id).await?.ok_or_else(|| missing(id))
}

// 4. Le repository : poser la question à la base.
let found = Entity::find_by_id(id).one(&self.database).await;

// 5. Le modèle : ce qui remonte.
pub struct Auteur { pub id: i64, pub content: AuteurContent }
```

Lisez-les de haut en bas pour l'aller, de bas en haut pour le retour. À chaque étage, le type change : un texte dans l'adresse, un `i64`, une ligne, un `Auteur`, du JSON.

## Dans quel ordre écrire ?

La demande voyage de l'extérieur vers l'intérieur. On écrit dans l'autre sens :

```schema
Écrire de l'intérieur vers l'extérieur
Le modèle : de quoi parle-t-on ?
Le repository : que faut-il lire ou ranger ?
Le service : que faut-il décider ?
Le contrôleur : que faut-il lire et répondre ?
La route : à quelle adresse, et pour qui ?
```

Chaque pièce ne s'appuie que sur celles déjà écrites. Vous pouvez donc compiler et tester à chaque pas.

## Écrire une nouvelle action

La bibliothèque imprime une carte par auteur, avec ses initiales. Sans date de naissance, la fiche est incomplète et la carte est refusée.

Posons à chaque phrase la question « à qui de le faire ? » :

| Phrase | Pièce |
|---|---|
| Les initiales de « Aya Mba » sont « AM » | Le domaine : cela ne dépend de rien |
| Trouver l'auteur | Le repository sait déjà le faire |
| Pas de date, pas de carte | Le service : il faut lire la fiche, puis décider |
| Rendre du JSON | Le contrôleur |
| À l'adresse `/auteurs/1/carte`, pour celles qui ont le droit de lire | La route |

Le domaine :

```rust modifier modules/catalogue/src/domain/auteur.rs
 impl AuteurContent {
+    /// Première lettre de chaque mot : `Aya Mba` devient `AM`.
+    #[must_use]
+    pub fn initiales(&self) -> String {
+        let mots = self.nom.split_whitespace();
+        let lettres = mots.filter_map(|mot| mot.chars().next());
+        lettres.flat_map(char::to_uppercase).collect()
+    }
+
     /// Siècle de naissance : 1970 appartient au vingtième.
```

Le service :

```rust modifier modules/catalogue/src/application/auteur.rs
+    /// Initiales imprimées sur la carte. Une fiche sans date de naissance est refusée.
+    pub async fn carte(&self, id: i64) -> Result<String> {
+        let auteur = self.find(id).await?;
+        if auteur.content.naissance.is_none() {
+            return Err(Error::new(
+                ErrorKind::Conflict,
+                "la date de naissance manque",
+            ));
+        }
+        Ok(auteur.content.initiales())
+    }
+
     pub async fn create(&self, content: AuteurContent) -> Result<Auteur> {
```

`self.find` réemploie le geste existant : un auteur absent donne déjà 404.

Le contrôleur, puis la route :

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
+#[derive(Serialize, ToSchema)]
+struct CarteResponse {
+    initiales: String,
+}
+
+async fn carte(State(service): Service, Path(id): Path<i64>) -> Result<Json<CarteResponse>> {
+    let initiales = service.carte(id).await?;
+    Ok(Json(CarteResponse { initiales }))
+}
+
 async fn delete(State(service): Service, Path(id): Path<i64>) -> Result<StatusCode> {
```

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
         .put("/{id}", UPDATE, update)
         .summary("Auteur : remplacer")
         .description("Un champ absent ou inconnu est refusé.")
         .accepts::<AuteurRequest>()
         .returns::<AuteurResponse>(StatusCode::OK)
+        .get("/{id}/carte", READ, carte)
+        .summary("Auteur : carte à imprimer")
+        .returns::<CarteResponse>(StatusCode::OK)
         .delete("/{id}", DELETE, delete)
```

```bash serveur
fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue/auteurs
curl -s -w ' %{http_code}\n' -b ../moi.txt $A/1/carte
curl -s -w ' %{http_code}\n' -b ../moi.txt $A/999/carte
curl -s -w ' %{http_code}\n' $A/1/carte
```

```text attendu
{"initiales":"AM"} 200
auteur 999 introuvable
404
401
```

Vous n'avez écrit ni la lecture du numéro, ni le 404, ni le 401.

## Tester la décision

Le service a déjà un faux repository dans ses tests. Il suffit donc de quelques lignes :

```rust modifier modules/catalogue/src/application/auteur.rs
     #[tokio::test]
+    async fn refuse_une_carte_sans_date() {
+        let service = AuteurService::new(Arc::new(MockAuteurRepository::default()));
+        let complet = service.create(content()).await.unwrap();
+        assert_eq!(service.carte(complet.id).await, Ok("E".to_owned()));
+        let sans_date = AuteurContent {
+            naissance: None,
+            ..content()
+        };
+        let incomplet = service.create(sans_date).await.unwrap();
+        let refus = service.carte(incomplet.id).await.unwrap_err();
+        assert_eq!(refus.kind, ErrorKind::Conflict);
+    }
+
+    #[tokio::test]
     async fn limite_la_taille_des_pages() {
```

| Morceau | Ce qu'il fait |
|---|---|
| `MockAuteurRepository` | Un faux repository, qui garde les auteurs en mémoire. `mock` veut dire « imitation » |
| `content()` | Un auteur d'exemple, déjà écrit dans ce fichier de tests |
| `..content()` | Le même auteur, sauf la date de naissance, remplacée par `None` |
| `.unwrap()` | « Cela doit réussir » |
| `.unwrap_err()` | L'inverse : « cela doit échouer, donne-moi l'erreur » |
| `refus.kind` | La famille de l'erreur. On la compare, plutôt que la phrase, qui peut changer |

Le service ne voit pas la différence, car il demande seulement « quelqu'un qui range des auteurs ».

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
```

```text attendu
test result: ok
```

## Et les étapes communes à toutes les demandes ?

Certaines vérifications ne concernent pas un auteur, mais tout le monde : la taille, le débit, l'origine, la langue, le journal. Elles entourent les routes. On les appelle **middlewares**, « ce qui est au milieu ».

> **Dans la vie.** À l'aéroport, le contrôle des bagages est le même pour tous les vols. Aucun pilote ne s'en occupe.

Imbolo pose lui-même les plus importantes. La leçon sur [la sécurité](/notions/securite/) les décrit toutes. Ce qui dépend d'une route s'écrit dans sa règle d'accès, ou dans la fonction.

## Où écrire ? Le test des trois questions

1. Est-ce vrai même sans ordinateur ? → `domain`.
2. Est-ce une suite d'étapes ou une décision ? → `application`.
3. Est-ce du JSON, une page, du SQL ? → `adapters`.

Avec le style `n-tiers`, les mêmes pièces portent d'autres noms de dossiers. Votre raisonnement ne change pas. La leçon sur [les architectures](/notions/architectures/) les compare.

## L'erreur classique : le contrôleur qui fait tout

```rust
// À éviter
async fn carte(State(base): State<DatabaseConnection>, Path(id): Path<i64>) -> … {
    let auteur = Entity::find_by_id(id).one(&base).await…
    if auteur.naissance.is_none() { … }
}
```

Cela marche. Puis on demande la même carte dans une page, et la règle est recopiée. Puis dans une tâche de nuit, et elle est recopiée encore. Le jour où elle change, on en oublie une. Dans le service, elle est écrite **une** fois.

`fw check` surveille ces frontières : une requête SeaORM dans `application` est refusée.

## Exercice : qui s'en occupe ?

Donnez une pièce à chaque phrase.

1. Un livre rendu en retard coûte dix centimes par jour.
2. Lire `?page=2` dans l'adresse.
3. On vérifie la carte, puis le livre, puis on enregistre le prêt.
4. Les dix derniers prêts, du plus récent au plus ancien.
5. Seules les personnes autorisées suppriment un auteur.

<details>
<summary>Voir la solution</summary>

1. Le domaine. La règle est vraie même avec un carnet en papier.
2. Le contrôleur, avec `Query` ou `Criteria`.
3. Le service : une suite d'étapes.
4. Le repository : la base sait trier.
5. La route, avec la règle `DELETE`.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Imprimer la carte des auteurs"
```

## À retenir

1. La route laisse entrer, le contrôleur traduit, le service décide, le repository range.
2. Un contrôleur sans règle est un bon contrôleur.
3. On écrit de l'intérieur vers l'extérieur : modèle, repository, service, contrôleur, route.
4. Une règle écrite dans le service vaut pour l'API, les pages et les tâches.
