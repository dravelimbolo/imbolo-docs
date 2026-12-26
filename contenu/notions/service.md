+++
titre = "Le service"
resume = "Placer les décisions du métier au bon endroit, enchaîner plusieurs étapes et les tester sans base de données."
minutes = 35
+++

## Le chef de cuisine

> **Dans la vie.** Le chef reçoit « un poulet pour la table 4 ». Il vérifie qu'il en reste, choisit la cuisson, enchaîne les étapes et dit non quand ce n'est pas possible. Peu importe si la commande vient de la salle, du téléphone ou d'une application.

Le **service** est ce chef. Il porte les décisions de votre application.

```schema
Vous êtes ici : au milieu
Le contrôleur : lui transmet une demande déjà traduite
Le service : vérifie, décide, enchaîne les étapes
Le domaine : lui donne les règles
Le repository : exécute ses demandes de lecture et d'écriture
```

Chaque fonction publique d'un service est un **cas d'usage** : une chose que l'on peut faire avec l'application. « Ajouter un auteur », « prêter un livre », « annuler une réservation ». Si vous lisez seulement la liste de ces fonctions, vous savez à quoi sert le programme.

## Son rôle

```schema
Une journée de service
Vérifier : la demande respecte-t-elle les règles ?
Lire : que sait-on déjà ?
Décider : oui, non, ou autrement ?
Agir : enregistrer, prévenir, calculer
Rendre : le résultat, ou une erreur claire
```

| C'est son travail | Ce n'est pas son travail |
|---|---|
| « Pas trouvé » devient une erreur | Choisir le numéro 404 |
| Vérifier le livre, puis le lecteur, puis prêter | Lire du JSON |
| Refuser un second prêt | Écrire la requête SQL |

Le service ne connaît ni le web, ni la base. C'est volontaire : on peut changer l'un et l'autre sans toucher aux décisions.

## Pourquoi c'est important

Sans service, une règle se retrouve recopiée dans l'API, dans la page et dans la tâche de nuit.

| Sans service | Avec un service |
|---|---|
| La règle est écrite trois fois | Elle est écrite une fois |
| On en oublie une en la changeant | On la change à un seul endroit |
| Il faut un serveur et une base pour la tester | Un test dure quelques millièmes de seconde |

## Où il se trouve

Dans `modules/catalogue/src/application/auteur.rs`. Ce fichier contient trois choses, de haut en bas :

```schema
Le fichier application/auteur.rs
Le trait AuteurRepository : ce que le service demande au stockage
La structure AuteurService : le service et ses cas d'usage
Le module tests : un faux stockage et les vérifications
```

## Lire un service, mot par mot

D'abord la structure :

```rust
pub struct AuteurService {
    repository: Arc<dyn AuteurRepository>,
}
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `struct AuteurService` | Le service. Il ne garde que ses outils, jamais les données d'une demande |
| `repository` | Son outil de rangement |
| `dyn AuteurRepository` | « N'importe quoi qui sait ranger des auteurs » |
| `Arc<…>` | Un partage : toutes les demandes en cours emploient le même outil |

Puis un cas d'usage :

```rust
pub async fn create(&self, content: AuteurContent) -> Result<Auteur> {
    check(&content)?;
    let item = self.repository.insert(content).await?;
    note(Deed::added(RESOURCE, item.id, &item.content.nom));
    Ok(item)
}
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `&self` | La fonction se sert des outils du service |
| `content: AuteurContent` | Un contenu du métier, déjà traduit par le contrôleur |
| `Result<Auteur>` | L'auteur enregistré, avec son numéro, ou une erreur |
| `check(&content)?` | Pose la question au domaine : « ce contenu est-il correct ? ». Si non, on s'arrête ici |
| `self.repository.insert(content)` | Demande l'enregistrement |
| `note(Deed::added(…))` | Annonce « un auteur est ajouté » au [journal de l'administration](/notions/administration/) |
| `Ok(item)` | Rend l'auteur enregistré |

Et un autre, plus court mais très utile :

```rust
pub async fn find(&self, id: i64) -> Result<Auteur> {
    self.repository.find(id).await?.ok_or_else(|| missing(id))
}
```

Le repository répond `Option<Auteur>` : quelqu'un, ou personne. Le service **décide** que « personne » est une erreur. `ok_or_else` fait exactement cela : « si la boîte est vide, rends cette erreur ».

## Écrire une décision

Une bénévole a modifié une fiche et effacé une date de naissance sans le vouloir. L'information est perdue. Nouvelle règle : **une date connue peut être corrigée, jamais effacée.**

Où l'écrire ? Il faut comparer l'ancienne fiche avec la nouvelle. C'est une lecture, puis une décision, puis une écriture : le travail d'un service.

```schema
La nouvelle étape dans update
Vérifier : le nom est-il correct ?
Lire : que disait l'ancienne fiche ?
Décider : une date connue disparaît-elle ? Alors non
Enregistrer : la fiche corrigée
```

```rust modifier modules/catalogue/src/application/auteur.rs
     pub async fn update(&self, id: i64, content: AuteurContent) -> Result<Auteur> {
         check(&content)?;
         let before = self.find(id).await?.content;
+        if before.naissance.is_some() && content.naissance.is_none() {
+            return Err(Error::new(
+                ErrorKind::Conflict,
+                "une date de naissance connue ne s'efface pas",
+            ));
+        }
         let updated = self.repository.update(id, content).await?;
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `let before = …` | L'ancienne fiche, déjà lue par le service. Si l'auteur n'existe pas, on s'arrête |
| `.is_some()` | « Il y avait une date » |
| `.is_none()` | « Il n'y en a plus » |
| `return Err(…)` | Refuse et sort. La ligne qui enregistre n'est jamais atteinte |
| `ErrorKind::Conflict` | La famille de l'erreur : la demande est claire, mais contredit ce que l'on sait |

Le service choisit une **famille**, pas un numéro. Imbolo la traduit en 409.

| Famille | Quand | Numéro |
|---|---|---|
| `NotFound` | Cela n'existe pas | 404 |
| `Conflict` | C'est contraire à l'état actuel | 409 |
| `Invalid` | Une valeur est incorrecte | 422 |
| `Forbidden` | Cette personne n'a pas le droit | 403 |

```bash serveur
fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue/auteurs/1
modifier() { curl -s -w ' %{http_code}\n' -b ../moi.txt -X PUT $A -H 'Content-Type: application/json' -d "$1"; }
modifier '{"nom":"Aya Mba","naissance":null}'
modifier '{"nom":"Aya Mba","naissance":"1970-03-09"}'
modifier '{"nom":"Aya Mba","naissance":"1970-03-08"}'
```

```text attendu
une date de naissance connue ne s'efface pas
409
"naissance":"1970-03-09"
200
"naissance":"1970-03-08"
200
```

La page de modification est protégée aussi. Vous n'y avez pas touché : elle appelle le même service.

## Tester la décision

Le fichier contient déjà un faux stockage, `MockAuteurRepository`. Il garde les auteurs en mémoire.

```rust modifier modules/catalogue/src/application/auteur.rs
     #[tokio::test]
+    async fn garde_une_date_connue() {
+        let service = AuteurService::new(Arc::new(MockAuteurRepository::default()));
+        let auteur = service.create(content()).await.unwrap();
+        let sans_date = AuteurContent {
+            naissance: None,
+            ..content()
+        };
+        let refus = service.update(auteur.id, sans_date).await.unwrap_err();
+        assert_eq!(refus.kind, ErrorKind::Conflict);
+        assert_eq!(service.find(auteur.id).await, Ok(auteur));
+    }
+
+    #[tokio::test]
     async fn limite_la_taille_des_pages() {
```

```schema
Lire ce test
Préparer : un service avec un faux stockage, et un auteur daté
Essayer : la même fiche, sans la date
Vérifier : c'est refusé, et l'ancienne fiche est intacte
```

`..content()` veut dire « tout le reste comme dans l'exemple ». La dernière ligne compte autant que la précédente : un refus qui aurait quand même modifié la fiche serait pire que pas de refus.

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
```

```text attendu
test result: ok
```

## Domaine ou service ?

Les deux contiennent des règles. Une question les sépare : **faut-il aller chercher quelque chose ?**

| Règle | A-t-on besoin d'autre chose que la fiche ? | Place |
|---|---|---|
| Un nom n'est pas vide | Non | Domaine |
| Un nom a 255 lettres au plus | Non | Domaine |
| Une date connue ne s'efface pas | Oui, de l'ancienne fiche | Service |
| Un lecteur emprunte cinq livres au plus | Oui, de ses prêts | Service |

## Qui crée le service ?

Personne n'écrit `AuteurService::new` dans un contrôleur. Au démarrage, `resources.rs`, tenu par `fw`, assemble les pièces :

```schema
L'assemblage, une seule fois, au démarrage
La base : une connexion est ouverte
Le repository : reçoit la base
Le service : reçoit le repository
Les routes : reçoivent le service, avec with_state
```

Recevoir ses outils au lieu de les fabriquer s'appelle l'**injection de dépendances**. C'est ce qui permet au test de donner un faux stockage : le service ne voit pas la différence.

## L'erreur classique : le service passe-plat

```rust
pub async fn delete(&self, id: i64) -> Result<bool> {
    self.repository.delete(id).await
}
```

Ce service transmet, mais ne décide rien : « rien n'a été supprimé » ressort comme un simple `false`, que chaque contrôleur devra interpréter. Le vrai `delete` transforme ce `false` en « introuvable ». La décision est prise une fois.

L'erreur inverse existe : un service de deux mille lignes. Quand un cas d'usage n'a plus de rapport avec les autres, donnez-lui son propre fichier.

## Exercice : une fiche à compléter

Une fiche **sans** date de naissance ne doit pas pouvoir être supprimée : on veut d'abord la compléter. Dans quel fichier écrivez-vous la règle, et à quoi ressemble-t-elle ?

<details>
<summary>Voir la solution</summary>

Dans le service, au début de `delete` : il faut lire la fiche avant de décider.

```rust
let auteur = self.find(id).await?;
if auteur.content.naissance.is_none() {
    return Err(Error::new(ErrorKind::Conflict, "compléter d'abord cette fiche"));
}
```

`self.find` rend aussi l'erreur « introuvable ». Ne gardez pas cette règle dans votre projet : les leçons suivantes suppriment de telles fiches.

</details>

```bash execute
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Garder les dates connues"
```

## À retenir

1. Le service vérifie, lit, décide, agit. Il ignore le web et la base.
2. Chaque fonction publique est un cas d'usage de votre application.
3. Il rend une famille d'erreur, Imbolo choisit le numéro.
4. Une règle qui demande une lecture va dans le service, les autres dans le domaine.
