+++
titre = "Notifications en direct"
resume = "Prévenir une personne pendant qu'elle regarde la page, sans qu'elle la recharge."
minutes = 35
+++

## Écrire ou téléphoner

D'habitude, le navigateur demande et l'application répond. Elle ne peut pas parler la première.

> **Dans la vie.** Envoyer une lettre chaque heure pour demander « alors, c'est prêt ? » est épuisant. Il vaut mieux rester en ligne au téléphone : dès que c'est prêt, la personne vous le dit. Un **WebSocket** est cet appel qui reste ouvert, dans les deux sens.

| Moyen | Arrive | Si la personne est absente |
|---|---|---|
| Notification en direct | Tout de suite | Perdue |
| Message électronique | Un peu plus tard | L'attend dans sa boîte |
| Donnée enregistrée | Quand elle ouvre la page | L'attend dans l'application |

Une notification est donc un petit plus. Une information importante doit toujours exister ailleurs.

## Ajouter le téléphone

```bash execute
fw add websocket
```

La commande crée le module `notifications` et son contrat. Un flux appartient toujours à une personne connectée : c'est pourquoi elle demande le module `auth`.

Sur les pages du serveur, il n'y a rien à écrire : les messages reçus s'affichent tout seuls.

```bash serveur
fw serve
```

Connectez-vous dans le navigateur et restez sur une page. Dans un autre terminal, prévenez tout le monde, avec la session de la personne administratrice :

```bash requete
curl -s -c ../session.txt http://127.0.0.1:3000/api/v1/auth/connexion \
  -H 'Content-Type: application/json' \
  -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
curl -s -b ../session.txt http://127.0.0.1:3000/api/v1/notifications \
  -H 'Content-Type: application/json' \
  -d '{"message":"La boutique ferme dans dix minutes."}' -w '%{http_code}'
```

```text attendu
202
```

`202` veut dire « c'est entendu ». Le message apparaît dans la page ouverte, sans la recharger.

## Prévenir depuis un autre module

Quand un achat est enregistré, prévenons la personne. `commandes` va parler à `notifications`, donc passer par son contrat, comme pour le catalogue :

```toml modifier fw.toml
-depend_de = ["catalogue"]
+depend_de = ["catalogue", "notifications"]
```

```toml modifier modules/commandes/Cargo.toml
 imbolo-runtime.workspace = true
+notifications-contract.workspace = true
 serde.workspace = true
```

```rust modifier modules/commandes/src/application/achat.rs
 use imbolo_runtime::{Error, Result};
+use notifications_contract::Notifications;
```

```rust modifier modules/commandes/src/application/achat.rs
     catalogue: Arc<dyn Catalogue>,
     commandes: Arc<CommandeService>,
+    notifications: Arc<dyn Notifications>,
 }
 
 impl Achats {
-    pub fn new(catalogue: Arc<dyn Catalogue>, commandes: Arc<CommandeService>) -> Self {
+    pub fn new(
+        catalogue: Arc<dyn Catalogue>,
+        commandes: Arc<CommandeService>,
+        notifications: Arc<dyn Notifications>,
+    ) -> Self {
         Self {
             catalogue,
             commandes,
+            notifications,
         }
     }
```

```rust modifier modules/commandes/src/application/achat.rs
-        self.commandes.create(content).await
+        let commande = self.commandes.create(content).await?;
+        let texte = format!("Commande {} enregistrée.", commande.id);
+        // L'achat est fait : un avis perdu ne doit pas l'annuler.
+        let _ = self.notifications.notify(Some(client), texte).await;
+        Ok(commande)
     }
```

```rust modifier modules/commandes/src/lib.rs
 use imbolo_runtime::job::Schedule;
+use notifications_contract::Notifications;
```

```rust modifier modules/commandes/src/lib.rs
     events: Events,
+    notifications: Arc<dyn Notifications>,
 ) -> Module {
```

```rust modifier modules/commandes/src/lib.rs
-    let achats = Arc::new(application::achat::Achats::new(catalogue, commandes));
+    let achats = application::achat::Achats::new(catalogue, commandes, notifications);
+    let achats = Arc::new(achats);
```

```bash execute
fw generate wiring
```

### Lire cet ajout

| Morceau | Ce qu'il fait |
|---|---|
| `notifications: Arc<dyn Notifications>` | L'achat demande un outil de plus. `dyn` veut dire « n'importe lequel, s'il tient cette promesse » |
| `.create(content).await?` | L'achat d'abord. S'il échoue, on s'arrête ici, et personne n'est prévenu |
| `format!("Commande {} …")` | La phrase montrée à l'écran |
| `.notify(Some(client), texte)` | Prévient cette personne, sur tous ses onglets |
| `Ok(commande)` | L'achat a réussi, que l'avis soit arrivé ou non |

`Some(client)` s'adresse à une seule personne, `None` à toutes celles qui sont connectées.

Regardez `let _ =`. D'habitude, ignorer une erreur est un défaut. Ici, c'est un choix, et le commentaire dit pourquoi.

<!-- verifier
curl -sN --max-time 6 -b ../session.txt --http1.1 http://127.0.0.1:3000/notifications/flux -H 'Connection: Upgrade' -H 'Upgrade: websocket' -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: c2VpemUtb2N0ZXRzLTE2IQ==' > ../flux.txt &
sleep 2
curl -sf -b ../session.txt http://127.0.0.1:3000/api/v1/commandes/achats -H 'Content-Type: application/json' -d '{"produit":6,"quantite":1}'
wait || true
grep -a 'enregistrée' ../flux.txt
-->

## L'erreur classique : compter dessus

Un client dont le téléphone passe dans un tunnel est déconnecté. Il se reconnecte tout seul, mais les messages du tunnel sont perdus.

> **Dans la vie.** Si la ligne coupe pendant que l'on vous dicte une adresse, vous n'avez pas l'adresse. Demandez aussi qu'on vous l'écrive.

Notre commande est enregistrée, et la personne la retrouvera : l'avis peut se perdre sans dommage.

## Ce qui est surveillé pour vous

| Risque | Protection |
|---|---|
| Un autre site ouvre le flux à la place de la personne | L'origine est vérifiée avant l'ouverture |
| Une session fermée continue d'écouter | Les droits sont revérifiés toutes les 30 secondes |
| Une personne ouvre des milliers de flux | 20 au plus par client |

## Exercice : un avis pour l'atelier

Quand un colis est créé, on veut prévenir toutes les personnes connectées. Où placer l'appel : dans `commandes`, ou dans la réaction de `preparation` ? Pourquoi ?

<details>
<summary>Voir la solution</summary>

Dans `preparation`. C'est ce module qui sait qu'un colis existe : `commandes` a seulement dit qu'une commande est passée.

Mais attention à la leçon précédente. La réaction peut être faite deux fois, et une notification part hors de la transaction : elle peut donc arriver deux fois. Pour un simple avis, c'est acceptable.

</details>

```bash execute
fw generate client
fw check --skip audit
git add --all
git commit --quiet --message "Prévenir en direct"
```

## À retenir

1. Un WebSocket reste ouvert : l'application peut parler la première.
2. Un module prévient avec `notify`, par le contrat.
3. Une notification peut se perdre : l'information importante est aussi enregistrée.
4. Ignorer une erreur est un choix à expliquer.
