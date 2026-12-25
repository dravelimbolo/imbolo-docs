+++
titre = "Tâches planifiées et événements"
resume = "Faire un travail plus tard, chaque nuit ou juste après, sans jamais le perdre."
minutes = 65
+++

## Plus tard, mais sûrement

Tout ne doit pas se faire pendant que la personne attend. Il y a deux raisons de remettre un travail :

> **Dans la vie.** Chaque soir après la fermeture, la boulangerie fait sa caisse : c'est une **tâche planifiée**. Et quand une commande est prise, on accroche un ticket en cuisine : la salle n'attend pas, la cuisine réagit quand elle peut. Ce ticket est un **événement**.

| Besoin | Outil |
|---|---|
| Chaque nuit, chaque lundi, toutes les 15 minutes | Tâche planifiée |
| Finir un travail du même module sans faire attendre | Tâche |
| Prévenir un autre module de ce qui vient d'arriver | Événement |

Les deux sont rangés dans la base de données. Si l'ordinateur s'éteint, le travail est toujours là au redémarrage.

## Une tâche planifiée : le bilan

Chaque nuit, la boutique reçoit le nombre de commandes. Une tâche a un nom et des données ; quelqu'un sait la faire :

```rust fichier modules/commandes/src/application/bilan.rs
//! Bilan régulier des commandes.

use std::sync::Arc;

use async_trait::async_trait;
use imbolo_runtime::Result;
use imbolo_runtime::job::{Attempt, Job, Worker};
use serde::{Deserialize, Serialize};

use super::commande::CommandeService;
use crate::domain::commande::CommandeSearch;

/// Envoyer le bilan. Rien à préciser : la tâche n'a pas de données.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bilan;

impl Job for Bilan {
    const NAME: &'static str = "commandes.bilan";
}

/// Façon de remettre un texte à la boutique. Le cas d'usage ne sait pas laquelle.
#[async_trait]
pub trait Remise: Send + Sync {
    async fn remettre(&self, sujet: &str, texte: String) -> Result<()>;
}

/// Sait faire le bilan.
pub struct Comptable {
    pub commandes: Arc<CommandeService>,
    pub remise: Arc<dyn Remise>,
}

#[async_trait]
impl Worker<Bilan> for Comptable {
    async fn run(&self, _: Bilan, _: Attempt) -> Result<()> {
        let nombre = self.commandes.count(&CommandeSearch::default()).await?;
        let texte = format!("Nombre de commandes : {nombre}");
        self.remise.remettre("Bilan des commandes", texte).await
    }
}
```

### Lire ce fichier

| Morceau | Ce qu'il fait |
|---|---|
| `struct Bilan;` | La fiche de travail. Elle est vide : « faire le bilan » suffit |
| `Serialize, Deserialize` | Permet de l'écrire dans la base, puis de la relire |
| `const NAME` | Son nom dans la base. Il doit être unique et ne plus changer |
| `trait Remise` | Une promesse : « je sais remettre un texte à la boutique » |
| `struct Comptable` | La personne qui travaille, avec ce qu'il lui faut : les commandes, et une façon de remettre le texte |
| `impl Worker<Bilan> for Comptable` | « Je sais faire un bilan » |
| `CommandeSearch::default()` | Une recherche sans aucun critère, donc toutes les commandes |
| `_: Bilan, _: Attempt` | La fiche et le numéro de l'essai. Le `_` dit que l'on n'en a pas besoin |

Trois rôles, trois types : la **fiche**, la **personne** qui la traite et l'**horaire**, qui vient plus bas. On les retrouve dans toutes les tâches.

Le comptable ne sait pas que le bilan part par message. C'est voulu : `application` ne doit connaître aucun outil technique, et `fw check` refuserait `imbolo_mail` ici. L'envoi se place avec les autres branchements, dans `adapters` :

```rust fichier modules/commandes/src/adapters/courrier.rs
//! Remet un texte à la boutique par message.

use async_trait::async_trait;
use imbolo_mail::{Mailer, Message};
use imbolo_runtime::Result;

use crate::application::bilan::Remise;

pub struct ParMessage(pub Mailer);

#[async_trait]
impl Remise for ParMessage {
    async fn remettre(&self, sujet: &str, texte: String) -> Result<()> {
        let message = Message {
            to: "boutique@example.org".to_owned(),
            subject: sujet.to_owned(),
            text: texte,
        };
        self.0.send(&message).await
    }
}
```

Ici on emploie `send`, pas `send_later`. Si l'envoi échoue, la tâche échoue, et Imbolo la recommence plus tard.

`build` dit quand la faire. Pour l'essayer sans attendre la nuit, commençons par « chaque minute » :

```rust modifier modules/commandes/src/application/mod.rs
 pub mod achat;
+pub mod bilan;
 pub mod commande;
```

```rust modifier modules/commandes/src/adapters/mod.rs
+pub mod courrier;
 pub mod http;
```

```rust modifier modules/commandes/src/lib.rs
 use imbolo_data::sea_orm::DatabaseConnection;
+use imbolo_data::tasks::Tasks;
+use imbolo_mail::Mailer;
 use imbolo_runtime::access::Routes;
+use imbolo_runtime::job::Schedule;
```

```rust modifier modules/commandes/src/lib.rs
 pub struct Module {
     pub routes: Routes,
+    pub tasks: Tasks,
 }
```

```rust modifier modules/commandes/src/lib.rs
-pub fn build(database: DatabaseConnection, catalogue: Arc<dyn Catalogue>) -> Module {
+pub fn build(
+    database: DatabaseConnection,
+    catalogue: Arc<dyn Catalogue>,
+    mailer: Mailer,
+) -> Module {
     let stockage = adapters::persistence::commande::repository(database.clone());
     let commandes = application::commande::service(stockage);
+    let comptable = application::bilan::Comptable {
+        commandes: Arc::clone(&commandes),
+        remise: Arc::new(adapters::courrier::ParMessage(mailer)),
+    };
     let achats = Arc::new(application::achat::Achats::new(catalogue, commandes));
     Module {
         routes: resources::routes(&database).merge(adapters::http::achat::routes(achats)),
+        tasks: Tasks::new(database).planned(
+            Schedule::every_minutes(1),
+            &application::bilan::Bilan,
+            comptable,
+        ),
     }
 }
```

```toml modifier modules/commandes/Cargo.toml
 imbolo-data.workspace = true
+imbolo-mail.workspace = true
 imbolo-runtime.workspace = true
```

`fw migrate` crée aussi la table où attendent les tâches :

```bash execute
fw generate wiring
fw migrate
```

```bash serveur
fw serve
```

Attendez une minute. Un nouveau fichier apparaît dans `messages` :

<!-- verifier
for i in $(seq 90); do grep -rqs 'Nombre de commandes' messages && break; sleep 1; done
grep -r --no-filename 'Nombre de commandes' messages | head -1
-->

```text attendu
Nombre de commandes : 1
```

Cela marche. Passez maintenant à chaque nuit, à 3 heures, heure de Paris :

```rust modifier modules/commandes/src/lib.rs
-            Schedule::every_minutes(1),
+            Schedule::daily(3, 0).zone("Europe/Paris"),
```

| Écriture | Départ |
|---|---|
| `Schedule::every_minutes(15)` | À 0, 15, 30 et 45 |
| `Schedule::daily(3, 0)` | Chaque jour à 3 h |
| `Schedule::weekly(Weekday::Monday, 8, 0)` | Chaque lundi à 8 h |

## Quand ça se passe mal

```schema
La vie d'une tâche
Écrite dans la base : elle ne peut plus se perdre
Essayée : en cas de succès, elle est retirée
Recommencée : après 1 seconde, puis 2, 4, jusqu'à 5 minutes
Mise de côté : au dixième échec, avec une ligne dans le journal
```

Une conséquence importante : une tâche peut être faite **deux fois**, si l'ordinateur s'éteint juste après le travail et juste avant de le noter.

> **Dans la vie.** Vous fermez la porte à clé, puis vous doutez. Vous recommencez : la porte est toujours fermée, tout va bien. Mais si vous doutez d'avoir salé la soupe, recommencer la gâche.

Écrivez donc des tâches comme la porte, pas comme la soupe. Deux bilans dans la boîte aux lettres, ce n'est pas grave. Deux paiements, si.

## Un événement : préparer le colis

Quand une commande est passée, l'atelier doit préparer un colis. `commandes` pourrait appeler l'atelier. Mais alors, une panne de l'atelier empêcherait d'acheter.

Avec un événement, `commandes` dit seulement : « une commande est passée ». Qui écoute ? Ce n'est pas son affaire.

| | Contrat | Événement |
|---|---|---|
| On dit | « Donne-moi le prix » | « Une commande est passée » |
| On attend une réponse | Oui | Non |
| Si l'autre est en panne | On échoue aussi | Il s'en occupera à son retour |

Les événements demandent une architecture qui les permet. Regardons d'abord ce que ce changement ferait, sans rien écrire :

```bash execute
fw generate client
git add --all
git commit --quiet --message "Envoyer un bilan chaque nuit"
fw evolve --to evenementiel --plan
```

`--apply` fait le changement sur une branche à part, et seulement si tous les tests passent avant et après. Il ne reste qu'à la fusionner :

```bash execute
fw evolve --to evenementiel --apply
git merge --ff-only evolution/evenementiel
```

Votre code n'a pas bougé. Seul le plan de l'application, `fw.toml`, autorise maintenant les modules à s'écouter.

## Annoncer

L'événement est public, il va donc dans le dossier des contrats :

```toml fichier contracts/commandes/Cargo.toml
[package]
name = "commandes-contract"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
imbolo-runtime.workspace = true
serde.workspace = true

[lints]
workspace = true
```

```rust fichier contracts/commandes/src/lib.rs
//! Événements des commandes.

use imbolo_runtime::event::Event;
use serde::{Deserialize, Serialize};

/// Une commande vient d'être enregistrée.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandePassee {
    pub commande: i64,
    pub produit: String,
}

impl Event for CommandePassee {
    const NAME: &'static str = "commandes.passee";
}
```

Il faut l'écrire **en même temps** que la commande. Sinon, une coupure entre les deux laisserait une commande sans colis. Une **transaction** garantit cela : tout est gardé, ou rien.

> **Dans la vie.** Au marché, on donne l'argent et on prend le panier dans le même geste. Personne ne part avec les deux.

```rust modifier modules/commandes/src/adapters/persistence/commande.rs
 use async_trait::async_trait;
+use commandes_contract::CommandePassee;
+use imbolo_data::events::Events;
 use imbolo_data::migration::{Migrations, prelude::*, schema};
```

```rust modifier modules/commandes/src/adapters/persistence/commande.rs
-    self, ActiveValue::Set, DatabaseConnection, PaginatorTrait, QuerySelect, entity::prelude::*,
+    self, ActiveValue::Set, DatabaseConnection, PaginatorTrait, QuerySelect, TransactionTrait,
+    entity::prelude::*,
 };
```

```rust modifier modules/commandes/src/adapters/persistence/commande.rs
-pub fn repository(database: DatabaseConnection) -> Arc<dyn CommandeRepository> {
-    Arc::new(DatabaseCommandeRepository { database })
+pub fn repository(database: DatabaseConnection, events: Events) -> Arc<dyn CommandeRepository> {
+    Arc::new(DatabaseCommandeRepository { database, events })
 }
 
 struct DatabaseCommandeRepository {
     database: DatabaseConnection,
+    events: Events,
 }
```

```rust modifier modules/commandes/src/adapters/persistence/commande.rs
     async fn insert(&self, content: CommandeContent) -> imbolo_runtime::Result<Commande> {
-        let saved = row(content).insert(&self.database).await;
-        saved.map(Into::into).map_err(|e| imbolo_data::error(&e))
+        let failed = |error| imbolo_data::error(&error);
+        let transaction = self.database.begin().await.map_err(failed)?;
+        let saved = row(content).insert(&transaction).await.map_err(failed)?;
+        let event = CommandePassee {
+            commande: saved.id,
+            produit: saved.produit.clone(),
+        };
+        self.events.record(&transaction, &event).await?;
+        transaction.commit().await.map_err(failed)?;
+        Ok(saved.into())
     }
```

### Lire cette écriture

| Ligne | Ce qu'elle fait |
|---|---|
| `let failed = …` | Un raccourci pour transformer une erreur de la base en erreur d'Imbolo |
| `self.database.begin()` | Ouvre la transaction |
| `row(content).insert(&transaction)` | Écrit la commande, en brouillon |
| `CommandePassee { … }` | Prépare l'annonce, avec le numéro que la base vient de donner |
| `self.events.record(&transaction, &event)` | Écrit l'annonce dans le même brouillon |
| `transaction.commit()` | Le brouillon devient définitif, en une seule fois |
| `saved.into()` | Transforme la ligne de la base en `Commande` |

Si une ligne échoue avant `commit`, rien n'est gardé : ni la commande, ni l'annonce.

```rust modifier modules/commandes/src/lib.rs
 use catalogue_contract::Catalogue;
+use imbolo_data::events::Events;
 use imbolo_data::migration::Migrations;
```

```rust modifier modules/commandes/src/lib.rs
     mailer: Mailer,
+    events: Events,
 ) -> Module {
-    let stockage = adapters::persistence::commande::repository(database.clone());
+    let stockage = adapters::persistence::commande::repository(database.clone(), events.clone());
```

```rust modifier modules/commandes/src/lib.rs
-        routes: resources::routes(&database).merge(adapters::http::achat::routes(achats)),
+        routes: resources::routes(&database, &events).merge(adapters::http::achat::routes(achats)),
```

```toml modifier modules/commandes/Cargo.toml
 catalogue-contract.workspace = true
+commandes-contract.workspace = true
 imbolo-data.workspace = true
```

```toml modifier Cargo.toml
 [workspace.dependencies]
+commandes-contract = { path = "contracts/commandes" }
```

## Réagir

L'atelier a sa propre ressource, les colis :

```bash execute
fw generate resource Colis commande:int produit:text pret:bool --plural colis --module preparation
```

Sa réaction crée un colis. Elle écrit dans la transaction qu'on lui donne, pour être comptée une seule fois :

```rust fichier modules/preparation/src/adapters/evenements.rs
//! Réactions de l'atelier.

use async_trait::async_trait;
use commandes_contract::CommandePassee;
use imbolo_data::events::Handler;
use imbolo_data::sea_orm::{ActiveModelTrait, ActiveValue::Set, DatabaseTransaction};
use imbolo_runtime::Result;

use super::persistence::colis::ActiveModel;

/// Prépare un colis par commande.
pub struct NouveauColis;

#[async_trait]
impl Handler<CommandePassee> for NouveauColis {
    async fn handle(&self, event: CommandePassee, transaction: &DatabaseTransaction) -> Result<()> {
        let colis = ActiveModel {
            commande: Set(event.commande),
            produit: Set(event.produit),
            pret: Set(false),
            ..Default::default()
        };
        let saved = colis.insert(transaction).await;
        saved.map(drop).map_err(|error| imbolo_data::error(&error))
    }
}
```

| Morceau | Ce qu'il fait |
|---|---|
| `impl Handler<CommandePassee>` | « Appelle-moi quand une commande est passée » |
| `event` | L'annonce, avec le numéro et le nom du produit |
| `transaction` | Le brouillon ouvert par Imbolo. Il y note aussi que l'annonce est traitée |
| `Set(event.commande)` | La valeur à écrire dans cette colonne |
| `..Default::default()` | Les autres colonnes, ici l'identifiant, sont laissées à la base |
| `saved.map(drop)` | Le colis enregistré ne sert plus : on garde seulement « réussi » ou « échoué » |

Le colis et la note « traitée » deviennent définitifs ensemble. C'est pour cela qu'une annonce reçue deux fois ne crée pas deux colis.

```rust modifier modules/preparation/src/adapters/mod.rs
+pub mod evenements;
 pub mod http;
```

```rust modifier modules/preparation/src/lib.rs
+use imbolo_data::events::Subscriptions;
 use imbolo_data::migration::Migrations;
```

```rust modifier modules/preparation/src/lib.rs
 pub struct Module {
     pub routes: Routes,
+    pub subscriptions: Subscriptions,
 }
```

```rust modifier modules/preparation/src/lib.rs
         routes: resources::routes(&database),
+        subscriptions: Subscriptions::new("preparation", database)
+            .on(adapters::evenements::NouveauColis),
     }
```

```toml modifier modules/preparation/Cargo.toml
 axum.workspace = true
+commandes-contract.workspace = true
 imbolo-data.workspace = true
```

```toml modifier fw.toml
 [modules.preparation]
+ecoute = ["commandes"]
```

```bash execute
fw generate wiring
fw migrate
```

Achetez un produit, puis regardez les colis :

```bash requete
curl -s -c ../session.txt http://127.0.0.1:3000/api/v1/auth/connexion \
  -H 'Content-Type: application/json' \
  -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
curl -s -b ../session.txt http://127.0.0.1:3000/api/v1/commandes/achats \
  -H 'Content-Type: application/json' -d '{"produit":4,"quantite":1}'
sleep 2
curl -s -b ../session.txt http://127.0.0.1:3000/api/v1/preparation/colis
```

```text attendu
"produit":"Produit 4","pret":false
```

Le `sleep 2` n'est pas un hasard : le colis arrive un court instant après la commande. Quand vous écrivez un test, attendez le résultat au lieu de le supposer.

## Un message à ne pas perdre

Dans la leçon sur les messages, `send_later` gardait le message en mémoire : une coupure, et il disparaissait. Une tâche confiée à la base n'a pas ce défaut.

> **Dans la vie.** Retenir une course de tête, c'est `send_later`. L'écrire sur la liste du réfrigérateur, c'est une tâche.

Prévenons la boutique de chaque commande. Voici la tâche, et qui la fait :

```rust fichier modules/commandes/src/application/avis.rs
//! Avis envoyé à la boutique pour chaque commande.

use std::sync::Arc;

use async_trait::async_trait;
use imbolo_runtime::Result;
use imbolo_runtime::job::{Attempt, Job, Worker};
use serde::{Deserialize, Serialize};

use super::bilan::Remise;

/// Avis à remettre.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Avis {
    pub texte: String,
}

impl Job for Avis {
    const NAME: &'static str = "commandes.avis";
}

/// Remet les avis.
pub struct Facteur {
    pub remise: Arc<dyn Remise>,
}

#[async_trait]
impl Worker<Avis> for Facteur {
    async fn run(&self, avis: Avis, _: Attempt) -> Result<()> {
        self.remise.remettre("Nouvelle commande", avis.texte).await
    }
}
```

```rust modifier modules/commandes/src/application/mod.rs
 pub mod achat;
+pub mod avis;
 pub mod bilan;
```

| Morceau | Ce qu'il fait |
|---|---|
| `struct Avis` | La fiche. Cette fois, elle porte une donnée : le texte à remettre |
| `struct Facteur` | Celui qui la traite |
| `Arc<dyn Remise>` | La même promesse que pour le bilan. Le code d'envoi n'est donc écrit qu'une fois |
| `avis.texte` | Le texte relu depuis la base |

`tasks::add` écrit la tâche dans la même transaction que la commande. Pas de commande, pas d'avis :

```rust modifier modules/commandes/src/adapters/persistence/commande.rs
+use crate::application::avis::Avis;
 use crate::application::commande::CommandeRepository;
```

```rust modifier modules/commandes/src/adapters/persistence/commande.rs
         self.events.record(&transaction, &event).await?;
+        let texte = format!("Commande {} : {}", saved.id, saved.produit);
+        imbolo_data::tasks::add(&transaction, &Avis { texte }).await?;
         transaction.commit().await.map_err(failed)?;
```

`planned` donnait une heure de départ. `on` dit seulement qui fait la tâche quand elle arrive :

```rust modifier modules/commandes/src/lib.rs
+    let remise = Arc::new(adapters::courrier::ParMessage(mailer));
+    let facteur = application::avis::Facteur {
+        remise: remise.clone(),
+    };
     let comptable = application::bilan::Comptable {
         commandes: Arc::clone(&commandes),
-        remise: Arc::new(adapters::courrier::ParMessage(mailer)),
+        remise,
     };
```

```rust modifier modules/commandes/src/lib.rs
-        tasks: Tasks::new(database).planned(
-            Schedule::daily(3, 0).zone("Europe/Paris"),
-            &application::bilan::Bilan,
-            comptable,
-        ),
+        tasks: Tasks::new(database)
+            .on::<application::avis::Avis>(facteur)
+            .planned(
+                Schedule::daily(3, 0).zone("Europe/Paris"),
+                &application::bilan::Bilan,
+                comptable,
+            ),
```

Achetez encore, puis cherchez l'avis dans les messages :

```bash requete
curl -s -b ../session.txt http://127.0.0.1:3000/api/v1/commandes/achats \
  -H 'Content-Type: application/json' -d '{"produit":10,"quantite":1}'
sleep 2
grep -rh ': Produit 10' messages
```

```text attendu
: Produit 10
```

## Exercice : la porte ou la soupe ?

Pour chaque tâche, dites si la faire deux fois est grave. Si oui, comment l'éviter ?

1. Mettre à jour le nombre de produits en vente.
2. Ajouter 10 euros sur une carte de fidélité.
3. Supprimer les paniers abandonnés depuis un mois.

<details>
<summary>Voir la solution</summary>

1. Sans danger, si l'on **écrit** le nombre exact. C'est grave si l'on **ajoute** un au nombre d'avant.
2. Grave. On note le numéro de la commande qui a donné ces 10 euros, et on refuse de le noter deux fois.
3. Sans danger : la seconde fois, il n'y a plus rien à supprimer.

Le secret est souvent d'écrire un résultat plutôt qu'une différence, ou de garder la trace de ce qui est déjà fait. Pour les événements, Imbolo garde cette trace : une réaction qui écrit dans la transaction reçue ne compte qu'une fois.

</details>

```toml fichier modules/preparation/traductions/en.toml
"Colis" = "Parcels"
"Commande" = "Order"
"Produit" = "Product"
"Pret" = "Ready"
```

```bash execute
fw generate wiring
fw generate client
fw check --skip audit
git add --all
git commit --quiet --message "Préparer un colis par commande"
```

## À retenir

1. Une tâche ou un événement est rangé dans la base : une coupure ne le perd pas.
2. Un événement annonce un fait, sans attendre de réponse.
3. La donnée et son annonce s'écrivent dans la même transaction.
4. Un travail peut être fait deux fois : écrivez-le pour que ce soit sans danger.
