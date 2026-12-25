+++
titre = "Route, contrôleur, service, repository"
resume = "Savoir qui fait quoi quand une demande arrive, et écrire une nouvelle action en passant par chaque pièce."
minutes = 40
+++

## Quatre personnes, quatre métiers

> **Dans la vie.** Au restaurant, le portier vous laisse entrer. Le serveur note la commande et rapporte l'assiette. Le chef décide comment préparer le plat. Le magasinier va chercher les ingrédients. Le chef ne court pas à la cave, et le magasinier ne parle pas aux clients.

Une application est organisée de la même façon :

```schema
Le chemin d'une demande
La route : le portier, elle vérifie l'adresse et le droit
Le contrôleur : le serveur, il lit la demande et rend la réponse
Le service : le chef, il applique les règles dans l'ordre
Le repository : le magasinier, il parle à la base
```

La réponse refait le chemin dans l'autre sens.

Voici où chaque pièce se trouve dans un module :

| Rôle | Dans Imbolo |
|---|---|
| L'adresse | `Routes`, dans `routes()` |
| Lire et répondre | Une fonction `async` de `adapters/http` : c'est le contrôleur |
| Les règles et les étapes | Un service de `application` |
| Parler à la base | Un repository de `adapters/persistence` |
| La chose elle-même | Une structure de `domain` |

Dans Imbolo, un contrôleur est une simple fonction. Il n'y a pas de classe à écrire, ni de nom obligatoire.

## Les voir dans un vrai module

Suivons `GET /api/v1/catalogue/auteurs/1`. Voici le code que `fw` a écrit, pièce par pièce.

**1. La route**, dans `adapters/http/auteur.rs` :

```rust
.get("/{id}", READ, find)
```

Une méthode, une adresse, une règle d'accès, une fonction. Rien d'autre.

**2. Le contrôleur**, juste en dessous :

```rust
async fn find(State(service): Service, Path(id): Path<i64>) -> Result<Json<AuteurResponse>> {
    Ok(Json(service.find(id).await?.into()))
}
```

Il fait trois petites choses : prendre `id` dans l'adresse, demander au service, transformer le résultat en JSON. Il ne contient **aucune règle**.

**3. Le service**, dans `application/auteur.rs` :

```rust
pub async fn find(&self, id: i64) -> Result<Auteur> {
    self.repository.find(id).await?.ok_or_else(|| missing(id))
}
```

C'est lui qui décide : « pas trouvé » devient une erreur 404.

**4. Le repository** est en deux morceaux. D'abord la demande, un trait dans `application/auteur.rs` :

```rust
async fn find(&self, id: i64) -> imbolo_runtime::Result<Option<Auteur>>;
```

Puis la réponse, dans `adapters/persistence/auteur.rs` :

```rust
let found = Entity::find_by_id(id).one(&self.database).await;
```

> **Dans la vie.** Le trait est le bon de commande : « il me faut des tomates ». La réponse peut venir du marché ou du supermarché. Le chef ne change pas sa recette.

Pourquoi ce détour ? Dans les tests, un faux magasinier répond de mémoire, sans base de données. Les tests du service durent quelques millièmes de seconde.

## Qui présente le service au contrôleur ?

Vous n'avez jamais écrit `AuteurService::new(…)`. Le fichier `resources.rs`, tenu par `fw`, s'en charge au démarrage :

```schema
L'assemblage, au démarrage
La base : une connexion est ouverte
Le repository : reçoit la base
Le service : reçoit le repository
Les routes : reçoivent le service, avec with_state
```

Donner à une pièce ce dont elle a besoin, au lieu de la laisser le chercher, s'appelle l'**injection de dépendances**. Ici, c'est du Rust ordinaire : si une pièce manque, la compilation échoue.

Dans le contrôleur, `State(service): Service` récupère ce qui a été donné.

## Écrire une nouvelle action

La bibliothèque imprime une carte par auteur, avec ses initiales. Sans date de naissance, la fiche est incomplète et la carte est refusée.

Posons à chaque phrase la question « à qui de le faire ? » :

| Phrase | Pièce |
|---|---|
| Les initiales de « Aya Mba » sont « AM » | Le domaine : cela ne dépend de rien |
| Pas de date, pas de carte | Le service : c'est une décision |
| À l'adresse `/auteurs/1/carte`, pour les personnes connectées | La route |
| Rendre du JSON | Le contrôleur |
| Trouver l'auteur | Le repository sait déjà le faire |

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
     /// Rend chaque champ incorrect avec son explication. Ajouter ici les règles du projet.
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

La route, puis le contrôleur :

```rust modifier modules/catalogue/src/adapters/http/auteur.rs
         .put("/{id}", WRITE, update)
         .summary("Auteur : remplacer")
         .description("Un champ absent ou inconnu est refusé.")
         .accepts::<AuteurRequest>()
         .returns::<AuteurResponse>(StatusCode::OK)
+        .get("/{id}/carte", READ, carte)
+        .summary("Auteur : carte à imprimer")
+        .returns::<CarteResponse>(StatusCode::OK)
         .delete("/{id}", WRITE, delete)
```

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

## Tester sans base

Le service a déjà un faux repository dans ses tests. Servons-nous-en :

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

Imbolo les pose lui-même, sans réglage. La leçon sur [la sécurité](/notions/securite/) les décrit toutes. Ce qui dépend d'une route s'écrit dans sa règle d'accès, ou dans la fonction.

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
5. Seul un administrateur supprime un auteur.

<details>
<summary>Voir la solution</summary>

1. Le domaine. La règle est vraie même avec un carnet en papier.
2. Le contrôleur, avec `Query` ou `Criteria`.
3. Le service : une suite d'étapes.
4. Le repository : la base sait trier.
5. La route, avec `Access::Role("admin")`.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Imprimer la carte des auteurs"
```

## À retenir

1. La route laisse entrer, le contrôleur traduit, le service décide, le repository range.
2. Un contrôleur sans règle est un bon contrôleur.
3. `fw` assemble les pièces. S'il en manque une, rien ne compile.
4. Une règle écrite dans le service vaut pour l'API, les pages et les tâches.
