+++
titre = "Créer une ressource et sa base de données"
resume = "Une commande crée la liste, les formulaires, l'API et la table. Vous écrivez les règles."
minutes = 45
+++

## Une boîte de fiches

Une boutique a des produits. On veut en ajouter, les lire, les corriger, les retirer.

> **Dans la vie.** À l'ancienne, un commerce garde une boîte de fiches : une fiche par produit, toujours les mêmes cases. La boîte est la **table**, la fiche est une **ligne**, la case est une **colonne**. La base de données est l'armoire où se rangent toutes les boîtes.

Une **ressource** est tout ce qu'il faut autour de cette boîte : les pages, les règles et le rangement.

## Une commande

```bash execute
fw generate resource Produit nom:text prix:int actif:bool note:text? --module catalogue
```

| Morceau | Sens |
|---|---|
| `Produit` | Le nom d'une fiche |
| `nom:text` | Une case de texte |
| `prix:int` | Un nombre entier, ici des centimes. Le type `decimal`, avec une virgule, est présenté dans [Décrire une entité complète](/notions/types/) |
| `actif:bool` | Oui ou non |
| `note:text?` | Le point d'interrogation rend la case facultative |
| `--module catalogue` | Le sujet qui range cette ressource |

Il faut maintenant fabriquer la boîte :

```bash execute
fw migrate
```

Une **migration** est une consigne de travaux : « ajouter cette table ». Chaque consigne est exécutée une fois et notée. Ainsi, votre ordinateur et celui de votre collègue ont la même armoire.

## Des exemples pour voir

```bash execute
fw generate demo catalogue
fw migrate
fw demo --yes
```

La première commande écrit 25 faux produits dans `modules/catalogue/src/demo.rs`, un fichier à vous. La dernière les ajoute à la base.

```bash serveur
fw serve
```

Connectez-vous, puis ouvrez `http://127.0.0.1:3000/catalogue/pages/produits`. Vous avez une liste avec recherche et tri, un formulaire d'ajout, la modification et la suppression.

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/catalogue/pages/produits | grep -F 'Produit 1<'
-->

Voir, ajouter, modifier et supprimer sont quatre droits. L'administrateur les a tous, et les donne aux autres. Ces règles sont en haut de `modules/catalogue/src/adapters/http/produit.rs`. Dans une boutique, tout le monde peut regarder la vitrine :

```rust modifier modules/catalogue/src/adapters/http/produit.rs
 /// Règle des lectures.
-pub(super) const READ: Access = Access::Permission("catalogue.produits.voir");
+pub(super) const READ: Access = Access::Public;
```

```bash execute
fw generate wiring
```

Cette commande met à jour le menu : le lien « Produits » était réservé aux personnes autorisées, il est maintenant montré à tous. Lancez-la après chaque changement de `fw.toml` ou d'une règle d'accès.

Deux tests créés avec la ressource surveillent ces règles : « sans connexion, la liste est refusée ». Ils vont protester, et c'est leur travail. Vous avez changé la règle exprès, alors changez aussi ce qu'ils attendent, pour l'API puis pour la page :

```rust modifier app/tests/catalogue_produits.rs
     let mut app = App::start();
-    assert_eq!(app.get(PATH).await.0, 401);
+    assert_eq!(app.get(PATH).await.0, 200);
     assert_eq!(app.post(PATH, json!({})).await.0, 401);

     app.login_as_member(&[]).await;
-    assert_eq!(app.get(PATH).await.0, 403);
-    app.login_as_member(&["catalogue.produits.voir"]).await;
     assert_eq!(app.get(PATH).await.0, 200);
```

```rust modifier app/tests/catalogue_produits_pages.rs
     let mut app = App::start();
-    let refused = app.page(PAGES).await;
-    assert_eq!(refused.status, 303);
-    assert!(refused.location.starts_with("/auth/pages/connexion?suite="));
+    assert_eq!(app.page(PAGES).await.status, 200);

     let link = format!("href=\"{PAGES}\"");
     app.login_as_member(&[]).await;
-    assert_eq!(app.page(PAGES).await.status, 403);
-    assert!(!app.page("/").await.body.contains(&link));
-
-    app.login_as_member(&["catalogue.produits.voir"]).await;
     let list = app.page(PAGES).await;
```

Le jour où quelqu'un ouvrira une porte sans le vouloir, ces tests le diront.

Les clients peuvent maintenant entrer. Montrez-leur la porte sur l'accueil :

```html modifier interface/templates/accueil.html
 <div class="actions">
-  {% call ui::lien_bouton("/horaires", "Voir les horaires") %}{% endcall %}
+  {% call ui::lien_bouton("/catalogue/pages/produits", "Voir les produits") %}{% endcall %}
+  {% call ui::lien_bouton("/horaires", "Voir les horaires", "secondaire") %}{% endcall %}
```

Un seul bouton est plein : c'est l'action la plus utile. Les autres restent en contour.

## Où est quoi ?

```schema
Un produit est ajouté : le trajet dans modules/catalogue
adapters/http : reçoit la demande et la lit
application : enchaîne les étapes
domain : vérifie les règles du métier
adapters/persistence : range dans la base
```

> **Dans la vie.** Dans un restaurant, la salle prend la commande, la cuisine applique la recette, la réserve range les aliments. La recette ne dépend ni de la couleur des chaises ni de la marque du frigo.

Le `domain` est la recette : il ne connaît ni le web ni la base. On peut donc le tester en un instant, et changer de base sans y toucher.

## Écrire une règle du métier

Aujourd'hui, on peut enregistrer un prix négatif. Ajoutez la règle dans le domaine :

```rust modifier modules/catalogue/src/domain/produit.rs
         let mut check = imbolo_runtime::rule::Check::new();
+        if self.prix <= 0 {
+            check.refuse("prix", "doit être supérieur à zéro");
+        }
```

`refuse` prend le nom du champ, puis la phrase à montrer sous ce champ.

Envoyons un produit faux à l'API, avec la session d'une personne administratrice. Dans le navigateur, le formulaire montre la même erreur sous le champ.

<!-- verifier
curl -s -b ../moi.txt http://127.0.0.1:3000/api/v1/catalogue/produits -H 'Content-Type: application/json' -d '{"nom":"","prix":-5,"actif":true,"note":null}' | tee ../refus.json
grep -F 'doit être supérieur à zéro' ../refus.json
grep -F 'certains champs sont incorrects' ../refus.json
-->

```json
{
  "kind": "invalid",
  "message": "certains champs sont incorrects",
  "fields": {
    "nom": "est obligatoire",
    "prix": "doit être supérieur à zéro"
  }
}
```

Une seule règle, écrite une seule fois, protège la page et l'API. Toutes les erreurs arrivent ensemble : la personne ne corrige pas son formulaire en cinq allers et retours.

## L'erreur classique : oublier la migration

Après `fw generate resource`, si vous lancez l'application sans `fw migrate`, elle vous arrête avec un message qui nomme la commande à lancer. L'armoire attendue n'est pas celle qui existe.

Une migration déjà jouée ne se modifie plus : la base ne la relira pas. Pour changer la table, on en ajoute une nouvelle à la fin.

## Lire l'API

Le même catalogue parle aussi aux programmes, en JSON :

```bash requete
curl -s 'http://127.0.0.1:3000/api/v1/catalogue/produits?search=produit&sort=-prix&size=1'
```

```text attendu
"nom":"Produit 25"
```

`sort=-prix` met le plus cher en premier. `size=1` demande un seul élément.

## Exercice : tester votre règle

Écrivez un test qui prouve qu'un prix nul est refusé. Il se place à la fin de `modules/catalogue/src/domain/produit.rs`. La leçon [Tester son code](/rust/tester-son-code/) rappelle comment faire.

1. Créez un `ProduitContent` avec un prix de zéro.
2. Appelez `errors()`.
3. Vérifiez que l'erreur concerne `prix`.

<details>
<summary>Voir la solution</summary>

```rust modifier modules/catalogue/src/domain/produit.rs
         ("note", Self::Note),
     ];
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn refuse_un_prix_nul() {
+        let produit = ProduitContent {
+            nom: "Lampe".to_owned(),
+            prix: 0,
+            actif: true,
+            note: None,
+        };
+        let errors = produit.errors();
+        assert_eq!(errors.len(), 1);
+        assert_eq!(errors[0].0, "prix");
+    }
+}
```

| Morceau | Ce qu'il fait |
|---|---|
| `#[cfg(test)]` | Ce code sert aux tests, il ne va pas dans l'application |
| `use super::*` | Emploie ce qui est écrit plus haut dans le fichier |
| `ProduitContent { … }` | Un produit correct, sauf son prix |
| `assert_eq!(errors.len(), 1)` | Une erreur exactement |
| `errors[0].0` | Le nom du champ de la première erreur |

Ce test ne démarre ni serveur ni base de données : il répond en un instant.

</details>

```bash execute
cargo test -p catalogue
fw check --skip audit
git add --all
git commit --quiet --message "Ajouter les produits"
```

## À retenir

1. Une ressource réunit les pages, l'API, les règles et la table.
2. Une migration est une consigne de travaux, jouée une seule fois.
3. Les règles du métier vont dans `domain`.
4. Le code créé est à vous : `fw` ne l'écrasera jamais.
