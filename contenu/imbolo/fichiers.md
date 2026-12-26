+++
titre = "Recevoir des fichiers"
resume = "Accepter une image envoyée par une personne, sans faire confiance à ce qu'elle annonce."
minutes = 35
+++

## Un colis n'est pas une lettre

Un formulaire ordinaire porte quelques mots. Un fichier est lourd, et surtout, on ne sait pas ce qu'il contient.

> **Dans la vie.** À l'accueil d'une entreprise, une lettre passe tout de suite. Un colis est pesé, regardé, étiqueté, puis rangé en réserve. Et l'étiquette collée par l'expéditeur ne suffit pas : on vérifie.

## Une ressource avec un fichier

La vitrine de la boutique montre des affiches. Une affiche a un titre et une image :

```bash execute
fw generate resource Affiche titre:text image:file? --module vitrine
fw migrate
fw generate client
```

Le type `file` est toujours facultatif, avec son point d'interrogation : on crée d'abord l'affiche, on joint l'image ensuite.

```schema
Joindre une image en deux temps
Créer l'affiche : elle reçoit un numéro
Envoyer l'image : à l'adresse de cette affiche
Plus tard : remplacer l'image ou la retirer, sans toucher au titre
```

Lancez l'application, connectez-vous et ouvrez `http://127.0.0.1:3000/vitrine/pages/affiches`. Ajoutez une affiche et ouvrez-la : le lien « Aucun fichier » de sa fiche permet d'envoyer l'image. La liste montre ensuite les images, comme une galerie.

```bash serveur
fw serve
```

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/api/v1/vitrine/affiches -H 'Content-Type: application/json' -d '{"titre":"Soldes"}'
printf '\x89PNG\r\n\x1a\n0000' > ../soldes.png
curl -sf -b ../moi.txt -X PUT -H 'Content-Type: application/octet-stream' --data-binary @../soldes.png 'http://127.0.0.1:3000/api/v1/vitrine/affiches/1/fichiers/image?name=soldes.png'
curl -sf -b ../moi.txt http://127.0.0.1:3000/api/v1/vitrine/affiches/1 | grep -F 'soldes.png'
curl -sf -b ../moi.txt http://127.0.0.1:3000/vitrine/pages/affiches | grep -F '/affiches/1/fichiers/image'
-->

## Par l'API

Un programme envoie le contenu du fichier tel quel :

```bash
curl -X PUT -H "Content-Type: application/octet-stream" --data-binary @soldes.png \
  "http://127.0.0.1:3000/api/v1/vitrine/affiches/1/fichiers/image?name=soldes.png"
```

| Demande sur `/api/v1/vitrine/affiches/1/fichiers/image` | Effet |
|---|---|
| `GET` | Lire l'image |
| `PUT` | L'ajouter ou la remplacer |
| `DELETE` | La retirer |

Les droits sont ceux de la ressource : il faut le rôle `admin` pour écrire.

## Ce qui est déjà surveillé

| Ce qu'une personne peut envoyer | Ce que fait Imbolo |
|---|---|
| Un fichier énorme | Refusé au-delà de 5 Mio. Le réglage est `FW_FILE_LIMIT` |
| Une page web nommée `photo.png` | Le contenu décide, pas le nom : seule une vraie image s'affiche |
| Un document | Se télécharge, sans jamais s'ouvrir comme une page de votre site |

Imbolo ne cherche pas de virus. Si des inconnus vous envoient des documents que d'autres ouvriront, il faut ajouter un antivirus.

## Refuser ce qui n'est pas une image

Pour l'instant, notre vitrine accepte aussi un document. C'est une règle du métier : elle va dans `application`.

> **Dans la vie.** À l'entrée de la réserve, on place une personne qui regarde chaque colis. Elle ne range rien elle-même : elle refuse, ou elle laisse passer.

Cette personne sera un type qui sait faire les mêmes gestes que la réserve, et qui ajoute son contrôle :

```rust fichier modules/vitrine/src/application/images.rs
//! Une affiche n'accepte qu'une image.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use imbolo_runtime::file::{File, FileInfo, FileStore};
use imbolo_runtime::{Error, ErrorKind, Result};

use super::affiche::AfficheRepository;

/// Contrôle chaque envoi, puis le confie au stockage.
pub struct ImagesSeulement(pub Arc<dyn AfficheRepository>);

#[async_trait]
impl FileStore for ImagesSeulement {
    async fn describe(&self, items: Vec<i64>) -> Result<HashMap<i64, FileInfo>> {
        self.0.image().describe(items).await
    }

    async fn read(&self, item: i64) -> Result<Option<File>> {
        self.0.image().read(item).await
    }

    async fn write(&self, item: i64, file: File) -> Result<bool> {
        if !file.info.is_image() {
            return Err(Error::new(ErrorKind::Invalid, "choisir une image"));
        }
        self.0.image().write(item, file).await
    }

    async fn remove(&self, item: i64) -> Result<bool> {
        self.0.image().remove(item).await
    }
}
```

### Lire ce contrôle

| Morceau | Ce qu'il fait |
|---|---|
| `struct ImagesSeulement(pub Arc<…>)` | Garde la vraie réserve à l'intérieur |
| `impl FileStore for ImagesSeulement` | Sait faire les quatre gestes d'une réserve |
| `self.0.image()` | La vraie réserve, celle qui écrit dans la base |
| `describe`, `read`, `remove` | Transmettent la demande sans rien changer |
| `write` | Regarde d'abord. `return Err(…)` arrête tout avant d'écrire |
| `Option<File>` | Un fichier, ou `None` si la fiche n'en a pas |
| `Result<bool>` | `true` si la fiche existait |

Cette façon de faire a un nom : un **décorateur**. On ajoute un contrôle autour d'un objet, sans toucher à cet objet.

`is_image` regarde le type trouvé dans le contenu, pas celui annoncé. Le service passe maintenant par ce contrôle :

```rust modifier modules/vitrine/src/application/mod.rs
 pub mod affiche;
+mod images;
```

```rust modifier modules/vitrine/src/application/affiche.rs
 use crate::domain::affiche::{Affiche, AfficheContent, AfficheSearch};
 
+use super::images::ImagesSeulement;
+
```

```rust modifier modules/vitrine/src/application/affiche.rs
 pub struct AfficheService {
     repository: Arc<dyn AfficheRepository>,
+    images: ImagesSeulement,
 }
```

```rust modifier modules/vitrine/src/application/affiche.rs
-        Self { repository }
+        let images = ImagesSeulement(Arc::clone(&repository));
+        Self { repository, images }
```

```rust modifier modules/vitrine/src/application/affiche.rs
     pub fn image(&self) -> &dyn imbolo_runtime::file::FileStore {
-        self.repository.image()
+        &self.images
     }
```

La page et l'API appellent toutes les deux `image()` : la règle vaut pour les deux.

<!-- verifier
curl -s -b ../moi.txt -X PUT -H 'Content-Type: application/octet-stream' -d 'bonjour' 'http://127.0.0.1:3000/api/v1/vitrine/affiches/1/fichiers/image?name=photo.png' | grep -F 'choisir une image'
-->

## Exercice : mettre les tests d'accord

Lancez `cargo test --workspace`. Deux tests échouent : ils envoyaient n'importe quel contenu.

1. Dans `app/tests/vitrine_affiches.rs`, le gros fichier doit commencer comme une image PNG.
2. Dans `app/tests/vitrine_affiches_pages.rs`, le faux document doit maintenant être refusé, avec le code 422.

<details>
<summary>Voir la solution</summary>

```rust modifier app/tests/vitrine_affiches.rs
-    let large = vec![7; 3 * 1024 * 1024];
+    let mut large = PNG.to_vec();
+    large.resize(3 * 1024 * 1024, 7);
```

```rust modifier app/tests/vitrine_affiches.rs
-    assert_eq!(app.header(&file, "content-type").await, BINARY);
```

```rust modifier app/tests/vitrine_affiches_pages.rs
     assert_eq!(
         app.upload("POST", &page, media_type, form.into()).await.0,
-        303
+        422
     );
-    let sent = app.page(&page).await;
-    assert!(sent.body.contains("essai.html"), "{}", sent.body);
-    assert!(
-        !sent.body.contains("<img"),
-        "une page envoyée ne s'affiche pas"
-    );
-    let removal = format!("{page}/suppression");
-    assert_eq!(
-        app.upload("POST", &removal, media_type, Vec::new()).await.0,
-        303
-    );
     assert!(!app.page(&page).await.body.contains("essai.html"));
```

| Ligne changée | Pourquoi |
|---|---|
| `PNG.to_vec()` | Commence par les octets d'une vraie image |
| `large.resize(3 * 1024 * 1024, 7)` | Complète jusqu'à 3 Mio |
| `422` au lieu de `303` | Avant, « c'est rangé, allez voir ». Maintenant, « c'est refusé » |

Le second test ne vérifie plus l'affichage d'un document, car il n'entre plus. Il vérifie qu'il est refusé et que rien n'est gardé.

</details>

```bash execute
fw check --skip audit
git add --all
git commit --quiet --message "Ajouter les affiches de la vitrine"
```

## À retenir

1. `image:file?` ajoute un fichier à une ressource, facultatif et envoyé à part.
2. Le contenu décide du type, jamais le nom.
3. Une règle sur les fichiers se place entre le service et le stockage.
4. Quand une règle change, les tests changent avec elle, exprès.
