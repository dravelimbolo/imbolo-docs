+++
titre = "Les événements"
resume = "Annoncer ce qui vient d'arriver, et laisser les autres modules réagir sans les connaître."
minutes = 45
+++

## L'annonce dans le hall

> **Dans la vie.** « Le livre 1 vient d'être prêté », dit le haut-parleur. L'accueil change l'étiquette, le chargé de statistiques note un trait. La personne qui a parlé ne sait pas qui écoute, et n'attend personne.

Un **événement** est un fait, au passé : « livre prêté ». Ce n'est pas un ordre.

| | Tâche | Contrat | Événement |
|---|---|---|---|
| On dit | « Fais ceci » | « Réponds-moi » | « Ceci est arrivé » |
| À qui | Son propre module | Un module précis | À qui veut l'entendre |
| On attend | Non | Oui | Non |
| Si l'autre est en panne | | On échoue | Il l'apprendra à son retour |

Aujourd'hui, prêter un livre ne le rend pas indisponible au catalogue. `prets` pourrait appeler `catalogue`. Mais le jour où l'on ajoute des statistiques, puis des réservations, `prets` appellerait tout le monde. Avec un événement, il n'appelle personne.

```schema
Du prêt au catalogue
Écrire : le prêt et son annonce vont ensemble dans la base des prêts
Livrer : Imbolo porte l'annonce au catalogue
Réagir : le catalogue change le livre, et note qu'il a reçu cette annonce
```

## Permettre les événements

Ils demandent l'organisation `evenementiel`. Regardons d'abord ce que ce changement ferait :

```bash execute
fw evolve --to evenementiel --plan
fw evolve --to evenementiel --apply
git merge --quiet --ff-only evolution/evenementiel
```

`--plan` n'écrit rien. `--apply` lance tous vos tests avant et après, sur une branche à part. Votre code n'a pas changé : seul `fw.toml` autorise maintenant les modules à s'écouter.

## Décrire l'événement

Tout le monde doit pouvoir le lire. Il va donc dans les contrats :

```toml fichier contracts/prets/Cargo.toml
[package]
name = "prets-contract"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
imbolo-runtime.workspace = true
serde.workspace = true

[lints]
workspace = true
```

```rust fichier contracts/prets/src/lib.rs
//! Événements des prêts.

use imbolo_runtime::event::Event;
use serde::{Deserialize, Serialize};

/// Un livre vient d'être prêté.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivrePrete {
    pub livre: i64,
}

impl Event for LivrePrete {
    const NAME: &'static str = "prets.livre_prete";
}
```

| Morceau | Ce qu'il fait |
|---|---|
| `struct LivrePrete` | Le fait, au passé. Il porte seulement le numéro du livre |
| `Serialize, Deserialize` | L'annonce devient du texte pour voyager, puis redevient une valeur |
| `impl Event for LivrePrete` | « Ceci est un événement » |
| `const NAME` | Son nom dans la base : le module, un point, le fait |

Pourquoi ne pas y mettre le nom du lecteur ? Parce que tous les modules qui écoutent le recevraient, sans en avoir besoin.

```toml modifier Cargo.toml
 [workspace.dependencies]
+prets-contract = { path = "contracts/prets" }
```

## Annoncer

`Events` se demande dans `build`, comme le reste. L'annonce rejoint la transaction que la leçon précédente avait ouverte :

```rust modifier modules/prets/src/adapters/persistence/pret.rs
 use async_trait::async_trait;
+use imbolo_data::events::Events;
 use imbolo_data::migration::{Migrations, prelude::*, schema};
```

```rust modifier modules/prets/src/adapters/persistence/pret.rs
     TransactionTrait, entity::prelude::*,
 };
+use prets_contract::LivrePrete;
```

```rust modifier modules/prets/src/adapters/persistence/pret.rs
-pub fn repository(database: DatabaseConnection) -> Arc<dyn PretRepository> {
-    Arc::new(DatabasePretRepository { database })
+pub fn repository(database: DatabaseConnection, events: Events) -> Arc<dyn PretRepository> {
+    Arc::new(DatabasePretRepository { database, events })
 }
 
 struct DatabasePretRepository {
     database: DatabaseConnection,
+    events: Events,
 }
```

```rust modifier modules/prets/src/adapters/persistence/pret.rs
         imbolo_data::tasks::add(&transaction, &tache).await?;
+        let annonce = LivrePrete { livre: saved.livre };
+        self.events.record(&transaction, &annonce).await?;
         transaction.commit().await.map_err(failed)?;
```

### Lire l'annonce

| Ligne | Ce qu'elle fait |
|---|---|
| `events: Events` | L'outil d'annonce, rangé à côté de la base |
| `LivrePrete { livre: saved.livre }` | Prépare l'annonce, avec le livre qui vient d'être enregistré |
| `.record(&transaction, &annonce)` | Écrit l'annonce dans la transaction du prêt. Rien n'est encore envoyé |
| `transaction.commit()` | Le prêt, le message à envoyer et l'annonce deviennent définitifs ensemble |

`record` veut dire « enregistrer ». Imbolo lit ensuite ces lignes et porte chacune à ceux qui écoutent.

```rust modifier modules/prets/src/lib.rs
+use imbolo_data::events::Events;
 use imbolo_data::migration::Migrations;
```

```rust modifier modules/prets/src/lib.rs
-pub fn build(database: DatabaseConnection, mailer: Mailer) -> Module {
-    let stockage = adapters::persistence::pret::repository(database.clone());
+pub fn build(database: DatabaseConnection, mailer: Mailer, events: Events) -> Module {
+    let stockage = adapters::persistence::pret::repository(database.clone(), events.clone());
```

```rust modifier modules/prets/src/lib.rs
-        routes: resources::routes(&database),
+        routes: resources::routes(&database, &events),
```

```toml modifier modules/prets/Cargo.toml
 imbolo-runtime.workspace = true
+prets-contract.workspace = true
 serde.workspace = true
```

## Réagir

Le catalogue reçoit l'annonce avec une transaction **déjà ouverte**. Il écrit dedans :

```rust fichier modules/catalogue/src/adapters/annonces.rs
//! Réactions du catalogue à ce qui se passe ailleurs.

use async_trait::async_trait;
use imbolo_data::events::Handler;
use imbolo_data::sea_orm::{
    ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, sea_query::Expr,
};
use imbolo_runtime::Result;
use prets_contract::LivrePrete;

use super::persistence::livre::{Column, Entity};

/// Un livre prêté n'est plus disponible.
pub struct RendreIndisponible;

#[async_trait]
impl Handler<LivrePrete> for RendreIndisponible {
    async fn handle(&self, annonce: LivrePrete, transaction: &DatabaseTransaction) -> Result<()> {
        let change = Entity::update_many()
            .col_expr(Column::Disponible, Expr::value(false))
            .filter(Column::Id.eq(annonce.livre))
            .exec(transaction)
            .await;
        change.map(drop).map_err(|error| imbolo_data::error(&error))
    }
}
```

### Lire la réaction

| Morceau | Ce qu'il fait |
|---|---|
| `struct RendreIndisponible` | Celui qui réagit. Son nom dit ce qu'il fait |
| `impl Handler<LivrePrete>` | « Appelle-moi à chaque livre prêté » |
| `annonce` | L'annonce reçue. `annonce.livre` est le numéro |
| `Entity::update_many()` | Prépare une modification dans la table des livres |
| `.col_expr(Column::Disponible, …)` | Met `disponible` à faux |
| `.filter(Column::Id.eq(…))` | Seulement pour ce livre. Sans cette ligne, **tous** les livres changeraient |
| `.exec(transaction)` | Exécute dans la transaction reçue, pas ailleurs |
| `.map(drop)` | Le nombre de lignes changées ne nous intéresse pas |

Si le livre n'existe plus, aucune ligne ne change et la réaction réussit quand même. C'est voulu : il n'y a plus rien à rendre indisponible.

```rust modifier modules/catalogue/src/adapters/mod.rs
+pub mod annonces;
 pub mod http;
```

```rust modifier modules/catalogue/src/lib.rs
+use imbolo_data::events::Subscriptions;
 use imbolo_data::migration::Migrations;
```

```rust modifier modules/catalogue/src/lib.rs
     pub routes: Routes,
+    pub subscriptions: Subscriptions,
 }
```

```rust modifier modules/catalogue/src/lib.rs
         routes: resources::routes(&database),
+        subscriptions: Subscriptions::new("catalogue", database)
+            .on(adapters::annonces::RendreIndisponible),
     }
```

```toml modifier modules/catalogue/Cargo.toml
 imbolo-runtime = { workspace = true, features = ["cache"] }
+prets-contract.workspace = true
 serde.workspace = true
```

`Subscriptions::new("catalogue", database)` ouvre le carnet d'abonnements du module. Chaque `.on(…)` y ajoute une réaction. Pour réagir à deux annonces, écrivez deux `.on(…)`.

`fw.toml` déclare qui écoute qui. On lit l'architecture sans ouvrir le code :

```toml modifier fw.toml
 [modules.catalogue]
 database = "sqlite"
+ecoute = ["prets"]
```

```bash execute
fw generate wiring
fw migrate
```

```bash serveur
fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1
curl -sf -o /dev/null -b ../moi.txt $A/prets/prets -H 'Content-Type: application/json' \
  -d '{"livre":2,"lecteur":"Paul","courriel":"paul@example.org","retour":"2027-03-01","rendu":false}'
sleep 3
curl -s -b ../moi.txt $A/catalogue/livres/2
```

```text attendu
"titre":"Court","pages":40,"disponible":false
```

Le catalogue a réagi. `prets` ne le connaît toujours pas.

## Jamais perdu, jamais compté deux fois

| Moment de la panne | Ce qui se passe |
|---|---|
| Avant `commit` | Ni prêt, ni annonce |
| Après `commit`, avant la livraison | L'annonce attend dans la table `fw_outbox`, la boîte de départ, ou **outbox** |
| Le catalogue est arrêté | Nouveaux essais, jusqu'à 5 minutes entre deux |
| Pendant la réaction | Tout est annulé, puis recommencé |
| Après la réaction | La table `fw_inbox` a gardé le reçu : la deuxième livraison est ignorée |

Cela vaut pour ce que vous écrivez **dans la transaction reçue**. Un message envoyé depuis une réaction peut partir deux fois. Confiez-le plutôt à une tâche, dans cette même transaction.

## Trois surprises possibles

1. L'effet arrive un court instant après. Une page rechargée trop vite montre encore l'ancienne valeur.
2. L'ordre n'est pas garanti. « Rendu » peut arriver avant « prêté ».
3. La réaction ne passe pas par `LivreService`, donc son [cache](/notions/cache/) n'est pas vidé. « Les plus longs » peut montrer ce livre encore cinq minutes. Quand on ajoute un cache, on accepte sa durée.

## L'erreur classique : un ordre déguisé

`EnvoyerLeCourrier` n'est pas un événement, c'est un ordre. Le signe : il n'a de sens que pour un seul destinataire. Nommez le fait, `LivrePrete`, et laissez le courrier décider qu'il est concerné.

Et un nom d'événement ne change plus. Des annonces attendent peut-être dans la base sous l'ancien nom. Un nouveau champ doit être facultatif, pour la même raison.

## Exercice : le retour

Quand un livre est rendu, il redevient disponible. Quel événement écrivez-vous, où l'annoncez-vous, et quel piège vous attend ?

<details>
<summary>Voir la solution</summary>

`LivreRendu { livre }`, dans `contracts/prets`. On l'annonce dans `update`, avec une transaction comme dans `insert`, mais seulement si `rendu` **passe** de faux à vrai. Corriger une faute dans le nom d'un lecteur ne rend pas le livre une deuxième fois.

Le piège est l'ordre. Un livre rendu à 10 h et prêté à 10 h 01 peut voir ses annonces arriver à l'envers, et rester « disponible ». La parade : joindre le moment à chaque annonce, et ignorer celle qui est plus vieille que la dernière reçue.

</details>

```bash execute
cargo fmt --all
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Annoncer les prêts au catalogue"
```

## À retenir

1. Un événement est un fait au passé, pas un ordre.
2. Le fait et son annonce s'écrivent dans la même transaction.
3. La réaction écrit dans la transaction reçue : elle compte une seule fois.
4. L'effet arrive bientôt, pas tout de suite.
