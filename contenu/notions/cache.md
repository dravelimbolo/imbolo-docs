+++
titre = "Garder un résultat en mémoire"
resume = "Aller plus vite en ne refaisant pas le même travail, sans jamais montrer une réponse fausse."
minutes = 25
+++

## Le livre resté sur le comptoir

> **Dans la vie.** Un livre est demandé vingt fois par jour. Au lieu de retourner au sous-sol chaque fois, le bibliothécaire le garde sur le comptoir. Mais si une nouvelle édition arrive au sous-sol, il faut penser à changer celui du comptoir.

Un **cache** est ce comptoir. Il est rapide, petit, et peut être en retard. Tout l'art est dans le dernier mot.

```schema
Lire avec un cache
Déjà là : la réponse est sur le comptoir, on la donne
Absente : on va la chercher dans la base
Gardée : on en laisse une copie, pour un temps limité
Changée : la donnée bouge, on jette la copie
```

Imbolo ne garde rien de lui-même. Une réponse un peu ancienne doit être votre choix.

## Faut-il un cache ?

| Situation | Cache ? |
|---|---|
| Une liste lue mille fois par minute, changée une fois par jour | Oui |
| Un calcul de trois secondes | Oui |
| La fiche d'un livre, lue en une milliseconde | Non : la base est déjà rapide |
| Un prix ou un stock qui sert à décider | Non : il doit être juste |
| Une liste avec recherche et pages | Non : trop de variantes |

Commencez par un index dans la base. Il accélère sans jamais mentir.

## L'ajouter

« Les livres les plus longs » est affiché sur la page d'accueil du site. Le résultat change rarement.

L'outil est une option, à demander dans le `Cargo.toml` du module :

```toml modifier modules/catalogue/Cargo.toml
-imbolo-runtime.workspace = true
+imbolo-runtime = { workspace = true, features = ["cache"] }
```

Le cache vit dans le service :

```rust modifier modules/catalogue/src/application/livre.rs
 pub struct LivreService {
     repository: Arc<dyn LivreRepository>,
+    longs: Cache<u64, Vec<Livre>>,
 }
```

```rust modifier modules/catalogue/src/application/livre.rs
-        Self { repository }
+        // Au plus dix réponses, cinq minutes chacune.
+        let longs = Cache::new(10, Duration::from_mins(5));
+        Self { repository, longs }
```

```rust modifier modules/catalogue/src/application/livre.rs
         let nombre = nombre.clamp(1, MAXIMUM_PAGE_SIZE);
-        self.repository.plus_longs(nombre).await
+        let lire = self.repository.plus_longs(nombre);
+        self.longs.read(nombre, lire).await
     }
```

`read` reçoit une **clé** et la façon de trouver la réponse. Ici la clé est le nombre demandé : « les 3 plus longs » et « les 10 plus longs » sont deux réponses différentes.

### Lire ce code

| Morceau | Ce qu'il fait |
|---|---|
| `Cache<u64, Vec<Livre>>` | Un comptoir où l'on retrouve une liste de livres à partir d'un nombre |
| `Cache::new(10, …)` | Dix réponses au plus. La onzième fait partir une ancienne |
| `Duration::from_mins(5)` | Après cinq minutes, la copie est jetée, même si rien n'a changé |
| `nombre.clamp(1, …)` | Ramène un nombre fou dans des limites raisonnables, **avant** de s'en servir de clé |
| `let lire = …` | Prépare la question à la base, sans la poser encore |
| `.read(nombre, lire).await` | Copie présente : elle est rendue, et `lire` ne sert pas. Absente : `lire` est exécuté, puis gardé |

Le quatrième morceau mérite l'attention. En Rust, une fonction `async` ne travaille pas tant que personne ne l'attend avec `.await`. C'est pour cela que l'on peut donner la question au cache et le laisser décider.

## Penser à oublier

C'est la moitié du travail. Un livre ajouté, modifié ou supprimé peut changer la réponse :

```rust modifier modules/catalogue/src/application/livre.rs
         self.check_links(&content).await?;
-        self.repository.insert(content).await
+        let livre = self.repository.insert(content).await?;
+        self.longs.clear();
+        Ok(livre)
     }
```

```rust modifier modules/catalogue/src/application/livre.rs
         let updated = self.repository.update(id, content).await?;
+        self.longs.clear();
         updated.ok_or_else(|| missing(id))
```

```rust modifier modules/catalogue/src/application/livre.rs
         if self.repository.delete(id).await? {
+            self.longs.clear();
             Ok(())
```

On jette la copie **après** l'écriture. Avant, quelqu'un pourrait la refaire avec l'ancienne donnée.

Il reste les imports :

```rust modifier modules/catalogue/src/application/livre.rs
 use std::sync::Arc;
+use std::time::Duration;
 
 use async_trait::async_trait;
+use imbolo_runtime::cache::Cache;
```

## Vérifier

```bash serveur
fw serve
```

```bash requete
A=http://127.0.0.1:3000/api/v1/catalogue/livres
curl -s -b ../moi.txt $A/plus-longs | grep -o '"titre":"[^"]*"' | head -1
curl -sf -o /dev/null -b ../moi.txt $A -H 'Content-Type: application/json' \
  -d '{"titre":"La grande forêt","pages":1200,"disponible":true,"auteur_id":1}'
curl -s -b ../moi.txt $A/plus-longs | grep -o '"titre":"[^"]*"' | head -1
```

```text attendu
"titre":"Le fleuve"
"titre":"La grande forêt"
```

Sans les lignes `clear`, la deuxième réponse serait encore « Le fleuve », pendant cinq minutes.

## Tout ce que sait faire `Cache`

| Fonction | Effet |
|---|---|
| `Cache::new(taille, durée)` | Les deux limites sont obligatoires |
| `read(clé, calcul).await` | Rend la copie, ou fait le calcul |
| `remove(&clé).await` | Jette une copie |
| `clear()` | Jette tout |

Si cent personnes demandent la même clé au même instant, le calcul est fait **une** fois. Une erreur n'est jamais gardée : la demande suivante recommence.

## L'erreur classique : la réponse d'un autre

```rust
self.prets.read("mes-prets", …)
```

La première personne lit ses prêts. La deuxième reçoit… ceux de la première. La clé doit contenir **tout** ce qui change la réponse : ici, `personne.id`. C'est une fuite de données, et aucun test à une seule personne ne la voit.

## Ce qu'il faut savoir

1. Chaque programme a son propre comptoir. Avec deux copies de l'application, `clear` ne vide que le sien. L'autre attend la fin de la durée.
2. Un redémarrage vide tout. C'est normal.
3. Ne remplissez pas un cache au milieu d'une transaction : elle peut encore être annulée.

## Exercice : quelle clé, quelle durée ?

1. Le nombre total de livres, montré en bas de page.
2. Les livres conseillés à une personne, dans sa langue.
3. Le nombre d'exemplaires restants, au moment de réserver.

<details>
<summary>Voir la solution</summary>

1. Une clé fixe, `()` par exemple, et dix minutes. Personne ne recompte.
2. `(personne.id, langue)`. Oublier l'un des deux montre la mauvaise liste.
3. Pas de cache. Deux personnes réserveraient le dernier exemplaire.

</details>

```bash execute
cargo fmt --all
cargo test --quiet -p catalogue
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Garder les livres les plus longs en mémoire"
```

## À retenir

1. Un cache échange un peu de vérité contre de la vitesse.
2. Une taille, une durée, et on jette quand la donnée change.
3. La clé contient tout ce qui change la réponse.
4. Mesurez avant : un index suffit souvent.
