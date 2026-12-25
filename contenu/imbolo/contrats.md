+++
titre = "Modules et contrats"
resume = "Faire travailler deux sujets ensemble sans les emmêler, pour pouvoir les séparer un jour."
minutes = 60
+++

## Deux métiers, une seule maison

La boutique a un catalogue. Il lui faut maintenant des commandes. Une commande a besoin du nom et du prix d'un produit. Le plus rapide serait de lire directement la table du catalogue. C'est aussi ainsi que naissent les applications que plus personne n'ose toucher.

> **Dans la vie.** Dans une entreprise, vous ne fouillez pas dans les tiroirs de la comptabilité. Vous demandez : « quel est le solde de ce compte ? ». La comptabilité peut changer ses tiroirs, son logiciel, son étage : votre question reste la même.

Le **contrat** est la liste des questions qu'un module accepte.

```schema
Une commande demande un prix
Commandes : pose une question prévue au contrat
Contrat : dit la forme de la question et de la réponse
Catalogue : répond, à sa manière
```

## Écrire le contrat

Il a son propre dossier, car il n'appartient ni à l'un ni à l'autre :

```toml fichier contracts/catalogue/Cargo.toml
[package]
name = "catalogue-contract"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
async-trait.workspace = true
imbolo-runtime.workspace = true
serde.workspace = true

[lints]
workspace = true
```

```rust fichier contracts/catalogue/src/lib.rs
//! Contrat du catalogue : seul élément visible des autres modules.

use async_trait::async_trait;
use imbolo_runtime::Result;
use serde::{Deserialize, Serialize};

/// Produit tel que les autres modules le voient.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Article {
    pub id: i64,
    pub nom: String,
    /// Prix en centimes.
    pub prix: i64,
}

/// Questions acceptées par le catalogue.
#[async_trait]
pub trait Catalogue: Send + Sync {
    /// Trouve un produit en vente.
    async fn article(&self, id: i64) -> Result<Article>;
}
```

| Morceau | Ce qu'il dit |
|---|---|
| `struct Article` | Ce que les autres modules reçoivent : trois informations, pas une de plus |
| `derive(… Clone, PartialEq …)` | L'article peut être copié et comparé |
| `trait Catalogue` | La liste des questions. Il y en a une |
| `async fn article(&self, id: i64)` | « Donne-moi l'article qui porte ce numéro » |
| `Result<Article>` | Un article, ou une explication du refus |

Un contrat est un trait, comme dans la leçon [Traits et types génériques](/rust/traits-et-generiques/). Il reste petit : seulement ce dont les autres ont besoin. La note interne du produit, par exemple, n'y est pas.

`Serialize` et `Deserialize` permettent à la réponse de voyager. Vous comprendrez pourquoi à la leçon sur [fw evolve](/imbolo/evoluer/).

## Le catalogue répond

```rust fichier modules/catalogue/src/application/vente.rs
//! Réponses du catalogue aux autres modules.

use std::sync::Arc;

use async_trait::async_trait;
use catalogue_contract::{Article, Catalogue};
use imbolo_runtime::{Error, ErrorKind, Result};

use super::produit::ProduitService;

/// Répond au contrat avec les produits enregistrés.
pub struct Vente(pub Arc<ProduitService>);

#[async_trait]
impl Catalogue for Vente {
    async fn article(&self, id: i64) -> Result<Article> {
        let produit = self.0.find(id).await?;
        if !produit.content.actif {
            return Err(Error::new(
                ErrorKind::Conflict,
                "ce produit n'est plus vendu",
            ));
        }
        Ok(Article {
            id,
            nom: produit.content.nom,
            prix: produit.content.prix,
        })
    }
}
```

### Lire cette réponse

| Morceau | Ce qu'il fait |
|---|---|
| `struct Vente(pub Arc<ProduitService>)` | Une enveloppe autour du service des produits. `Arc` le partage sans le copier |
| `impl Catalogue for Vente` | « Vente tient la promesse du contrat » |
| `self.0` | Le contenu de l'enveloppe, donc le service |
| `.find(id).await?` | Cherche le produit. S'il n'existe pas, `?` rend l'erreur 404 et la suite n'est pas exécutée |
| `ErrorKind::Conflict` | Le produit existe, mais il n'est plus en vente : réponse 409 |
| `Ok(Article { … })` | Copie seulement les trois informations promises |

La règle « un produit inactif ne se vend pas » est écrite ici, une seule fois. Aucun autre module n'a besoin de la connaître.

```rust modifier modules/catalogue/src/application/mod.rs
 pub mod produit;
+pub mod vente;
```

Le module annonce ensuite qu'il fournit ce contrat, dans son champ `contract` :

```rust modifier modules/catalogue/src/lib.rs
+use std::sync::Arc;
+
+use catalogue_contract::Catalogue;
 use imbolo_data::migration::Migrations;
```

```rust modifier modules/catalogue/src/lib.rs
 pub struct Module {
     pub routes: Routes,
+    pub contract: Arc<dyn Catalogue>,
 }
```

```rust modifier modules/catalogue/src/lib.rs
 pub fn build(database: DatabaseConnection) -> Module {
+    let stockage = adapters::persistence::produit::repository(database.clone());
+    let produits = application::produit::service(stockage);
     Module {
         routes: resources::routes(&database),
+        contract: Arc::new(application::vente::Vente(produits)),
     }
 }
```

```toml modifier modules/catalogue/Cargo.toml
 axum.workspace = true
+catalogue-contract.workspace = true
 imbolo-data.workspace = true
```

```toml modifier Cargo.toml
 [workspace.dependencies]
+catalogue-contract = { path = "contracts/catalogue" }
```

## Les commandes posent la question

Créons d'abord la ressource :

```bash execute
fw generate resource Commande client:int produit:text quantite:int total:int --module commandes
fw migrate
```

Une personne ne remplit pas le total elle-même. Écrivons donc l'achat : elle donne un produit et une quantité, le reste est calculé.

```rust fichier modules/commandes/src/application/achat.rs
//! Acheter un produit du catalogue.

use std::sync::Arc;

use catalogue_contract::Catalogue;
use imbolo_runtime::{Error, Result};

use super::commande::CommandeService;
use crate::domain::commande::{Commande, CommandeContent};

const MAXIMUM: i64 = 100;

/// Cas d'usage de l'achat.
pub struct Achats {
    catalogue: Arc<dyn Catalogue>,
    commandes: Arc<CommandeService>,
}

impl Achats {
    pub fn new(catalogue: Arc<dyn Catalogue>, commandes: Arc<CommandeService>) -> Self {
        Self {
            catalogue,
            commandes,
        }
    }

    /// Le prix vient du catalogue, jamais de la personne.
    pub async fn acheter(&self, client: i64, produit: i64, quantite: i64) -> Result<Commande> {
        if !(1..=MAXIMUM).contains(&quantite) {
            return Err(refus(format!("entre 1 et {MAXIMUM}")));
        }
        let article = self.catalogue.article(produit).await?;
        let total = article.prix.checked_mul(quantite);
        let content = CommandeContent {
            client,
            produit: article.nom,
            quantite,
            total: total.ok_or_else(|| refus("total trop élevé".to_owned()))?,
        };
        self.commandes.create(content).await
    }
}

fn refus(raison: String) -> Error {
    Error::invalid_fields(vec![("quantite", raison)])
}
```

### Lire l'achat, étape par étape

| Étape | Dans le code | Si ça ne va pas |
|---|---|---|
| Vérifier la quantité | `(1..=MAXIMUM).contains(&quantite)` | Refus sous le champ `quantite` |
| Demander le prix | `self.catalogue.article(produit).await?` | 404 ou 409, décidé par le catalogue |
| Calculer | `article.prix.checked_mul(quantite)` | `None` si le résultat est trop grand pour la machine |
| Préparer la fiche | `CommandeContent { … }` | `ok_or_else` change ce `None` en refus |
| Enregistrer | `self.commandes.create(content).await` | L'erreur de la base remonte |

L'ordre compte. On vérifie d'abord ce qui ne coûte rien, et on écrit en dernier. Un refus ne laisse donc aucune trace dans la base.

Pourquoi `checked_mul` et pas `*` ? Une multiplication trop grande arrêterait la demande en plein calcul, ou donnerait un total faux selon les réglages. `checked_mul` prévient.

```rust fichier modules/commandes/src/adapters/http/achat.rs
//! URL de l'achat.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use imbolo_runtime::Result;
use imbolo_runtime::access::{Access, Identity, Routes};
use imbolo_runtime::input::Input;
use imbolo_runtime::utoipa::{self, ToSchema};
use serde::{Deserialize, Serialize};

use crate::application::achat::Achats;

#[derive(Deserialize, ToSchema)]
struct Achat {
    produit: i64,
    quantite: i64,
}

#[derive(Serialize, ToSchema)]
struct Recu {
    commande: i64,
    produit: String,
    total: i64,
}

pub fn routes(achats: Arc<Achats>) -> Routes {
    Routes::new()
        .post("/achats", Access::Authenticated, acheter)
        .summary("Acheter un produit")
        .description("Le prix vient du catalogue. Un produit retiré de la vente est refusé.")
        .accepts::<Achat>()
        .returns::<Recu>(StatusCode::CREATED)
        .with_state(achats)
}

async fn acheter(
    State(achats): State<Arc<Achats>>,
    client: Identity,
    Input(achat): Input<Achat>,
) -> Result<(StatusCode, Json<Recu>)> {
    let commande = achats
        .acheter(client.id, achat.produit, achat.quantite)
        .await?;
    let recu = Recu {
        commande: commande.id,
        produit: commande.content.produit,
        total: commande.content.total,
    };
    Ok((StatusCode::CREATED, Json(recu)))
}
```

| Morceau | Ce qu'il fait |
|---|---|
| `struct Achat` | Ce que la personne envoie. Le prix n'y est pas : elle ne le choisit pas |
| `struct Recu` | Ce qu'elle reçoit |
| `ToSchema` | Décrit ces deux structures dans Swagger |
| `Input(achat)` | Le JSON reçu, déjà lu et vérifié |
| `State(achats)` | Le cas d'usage, donné plus haut par `.with_state(achats)` |
| `(StatusCode::CREATED, Json(recu))` | Le numéro 201, et le reçu en JSON |

`Identity` est la personne connectée. Elle vient de la session, pas de la demande : personne ne peut acheter au nom d'un autre.

```rust modifier modules/commandes/src/application/mod.rs
+pub mod achat;
 pub mod commande;
```

```rust modifier modules/commandes/src/adapters/http/mod.rs
+pub mod achat;
 pub mod commande;
```

```rust modifier modules/commandes/src/lib.rs
+use std::sync::Arc;
+
+use catalogue_contract::Catalogue;
 use imbolo_data::migration::Migrations;
```

```rust modifier modules/commandes/src/lib.rs
-pub fn build(database: DatabaseConnection) -> Module {
+pub fn build(database: DatabaseConnection, catalogue: Arc<dyn Catalogue>) -> Module {
+    let stockage = adapters::persistence::commande::repository(database.clone());
+    let commandes = application::commande::service(stockage);
+    let achats = Arc::new(application::achat::Achats::new(catalogue, commandes));
     Module {
-        routes: resources::routes(&database),
+        routes: resources::routes(&database).merge(adapters::http::achat::routes(achats)),
     }
 }
```

```toml modifier modules/commandes/Cargo.toml
 axum.workspace = true
+catalogue-contract.workspace = true
 imbolo-data.workspace = true
```

Enfin, la dépendance se déclare dans le plan de l'application :

```toml modifier fw.toml
 [modules.commandes]
+depend_de = ["catalogue"]
```

```bash execute
fw generate wiring
```

## Essayer

Le produit 2 est en vente à 20 centimes. Connectez-vous avec `curl`, puis achetez-en trois. L'option `-c` garde la session dans un fichier, hors du projet :

```bash requete
curl -s -c ../session.txt http://127.0.0.1:3000/api/v1/auth/connexion \
  -H 'Content-Type: application/json' \
  -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
curl -s -b ../session.txt http://127.0.0.1:3000/api/v1/commandes/achats \
  -H 'Content-Type: application/json' -d '{"produit":2,"quantite":3}'
```

```text attendu
"produit":"Produit 2","total":60
```

Le produit 1 n'est plus actif :

```bash requete
curl -s -b ../session.txt http://127.0.0.1:3000/api/v1/commandes/achats \
  -H 'Content-Type: application/json' -d '{"produit":1,"quantite":3}'
```

```text attendu
ce produit n'est plus vendu
```

## Le gardien : fw check

Un jour pressé, quelqu'un voudra contourner le contrat. `fw check` lit le code et refuse :

| Raccourci tenté | Réponse |
|---|---|
| Utiliser un module sans son contrat | Refusé |
| Utiliser un contrat absent de `depend_de` | Refusé |
| Deux modules qui dépendent l'un de l'autre | Refusé |
| Le domaine qui parle à la base de données | Refusé |

> **Dans la vie.** Une règle affichée au mur s'oublie. Une porte fermée à clé, non.

## L'erreur classique : un contrat trop bavard

On est tenté d'y mettre tout le module, « au cas où ». Chaque élément ajouté est une promesse à tenir longtemps. Ajoutez une question le jour où quelqu'un la pose.

## Exercice : qui peut lire les commandes ?

La ressource créée laisse toute personne connectée lire **toutes** les commandes. Réservez la lecture au rôle `admin`, puis mettez les tests d'accord.

1. La règle est dans `modules/commandes/src/adapters/http/commande.rs`.
2. Les tests `commandes_commandes.rs` et `commandes_commandes_pages.rs` décrivent l'ancienne règle, pour une personne connectée sans rôle.

<details>
<summary>Voir la solution</summary>

```rust modifier modules/commandes/src/adapters/http/commande.rs
-pub(super) const READ: Access = Access::Authenticated;
+pub(super) const READ: Access = Access::Role("admin");
```

```rust modifier app/tests/commandes_commandes.rs
     assert_eq!(app.login(&email, password).await, 200);
-    assert_eq!(app.get(PATH).await.0, 200);
+    assert_eq!(app.get(PATH).await.0, 403);
```

```rust modifier app/tests/commandes_commandes_pages.rs
     let list = app.page(PAGES).await;
-    assert_eq!(list.status, 200);
+    assert_eq!(list.status, 403);
     assert!(!list.body.contains("Ajouter un élément"));
```

Une règle créée automatiquement est un point de départ. C'est à vous de vous demander, pour chaque ressource : qui a le droit de voir ceci ?

</details>

Donnez enfin leurs mots anglais aux commandes, comme à la leçon précédente, et contrôlez le tout :

```toml fichier modules/commandes/traductions/en.toml
"Commande" = "Order"
"Commandes" = "Orders"
"Client" = "Customer"
"Produit" = "Product"
"Quantite" = "Quantity"
"Total" = "Total"
```

```bash execute
fw generate wiring
fw generate client
fw check --skip audit
git add --all
git commit --quiet --message "Ajouter les commandes"
```

## À retenir

1. Un module ne lit jamais les tables d'un autre : il lui pose une question.
2. Le contrat est un petit trait, dans son propre dossier.
3. `depend_de` déclare le lien, `fw check` refuse les raccourcis.
4. Pour chaque ressource, demandez qui peut la lire.
