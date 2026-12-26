+++
titre = "Les comptes et les rôles"
resume = "Reconnaître une personne, et décider de ce qu'elle a le droit de faire."
minutes = 35
+++

## Qui êtes-vous, et qu'avez-vous le droit de faire ?

Ces deux questions se ressemblent, mais elles sont différentes.

> **Dans la vie.** À l'hôtel, la réception vérifie votre pièce d'identité : elle sait **qui** vous êtes. Puis elle vous donne une carte qui ouvre votre chambre et la salle de sport, pas la cuisine : elle décide de **ce que vous pouvez faire**. Pendant le séjour, vous montrez la carte, pas votre pièce d'identité.

| À l'hôtel | Dans l'application |
|---|---|
| Pièce d'identité | Adresse électronique et mot de passe |
| Carte de chambre | Session, rangée dans un cookie du navigateur |
| Ce que la carte ouvre | Rôles du compte |

Bien écrire tout cela est difficile, et une erreur coûte cher. Imbolo le fournit.

## Le module est déjà là

`fw new` a créé `modules/auth`, avec ses pages, et l'espace d'administration. `fw migrate` a préparé sa base de données. Avec SQLite, le choix par défaut, cette base est un simple fichier : rien à installer.

Un projet créé sans comptes les reçoit plus tard avec `fw add auth`, puis `fw add admin`.

Avant d'aller plus loin, gardez une copie de votre travail avec Git.

```bash execute
git add --all
git commit --quiet --message "Ajouter les pages"
```

## Le premier administrateur

Il faut bien une première personne avec tous les droits. Créez-la depuis le terminal :

```bash execute
echo 'un-essai-sur-ma-machine' | fw superuser --email moi@example.org
```

Pour un vrai compte, tapez seulement `fw superuser` : la commande demande l'adresse et le mot de passe, sans l'afficher.

```bash serveur
fw serve
```

Ouvrez `http://127.0.0.1:3000/auth/pages/connexion` et connectez-vous avec ces valeurs. En haut à droite, la roue dentée ouvre l'administration : c'est là que cette personne crée les comptes des autres. Personne ne peut s'inscrire tout seul, sauf si vous l'ouvrez.

> Ce mot de passe est un exemple pour votre ordinateur. Pour une vraie application, choisissez-en un autre et ne l'écrivez jamais dans un fichier du projet.

<!-- verifier
curl -sf -c ../moi.txt http://127.0.0.1:3000/api/v1/auth/connexion -H 'Content-Type: application/json' -d '{"email":"moi@example.org","password":"un-essai-sur-ma-machine"}'
curl -sf -b ../moi.txt http://127.0.0.1:3000/api/v1/auth/moi | grep admin
-->

Un mot de passe fait au moins 12 caractères. Une phrase est plus facile à retenir et plus difficile à deviner qu'un mot compliqué.

## Protéger une page

Ajoutons une page réservée à l'équipe :

```html fichier interface/templates/equipe.html
{% extends "gabarits/page.html" %}

{% block titre %}Équipe{% endblock %}

{% block contenu %}
<h1>Réservé à l'équipe</h1>
<p>Le code de l'alarme est derrière le tableau.</p>
{% endblock %}
```

```rust modifier interface/src/boutique.rs
         .page("/horaires", Access::Public, horaires)
+        .page("/equipe", Access::Role("admin"), equipe)
```

```rust modifier interface/src/boutique.rs
 async fn contact(frame: Frame) -> Page<ContactPage> {
     Page(ContactPage { frame })
 }
+
+#[derive(Template)]
+#[template(path = "equipe.html")]
+struct EquipePage {
+    frame: Frame,
+}
+
+async fn equipe(frame: Frame) -> Page<EquipePage> {
+    Page(EquipePage { frame })
+}
```

| Morceau | Ce qu'il fait |
|---|---|
| `.page("/equipe", …, equipe)` | Relie l'adresse à la fonction |
| `struct EquipePage` | Cette page n'a besoin que du cadre commun |
| `async fn equipe` | Ne vérifie rien. Quand elle est appelée, le droit est déjà contrôlé |

Une seule partie de la route a décidé : `Access::Role("admin")`.

| Règle | Qui passe |
|---|---|
| `Access::Public` | Tout le monde |
| `Access::Authenticated` | Toute personne connectée |
| `Access::Role("admin")` | Les personnes qui ont ce rôle |
| `Access::Permission("…")` | Les personnes qui ont ce droit, donné par l'administrateur |

Demandons la page sans être connecté :

```bash requete
curl -s http://127.0.0.1:3000/equipe
```

```text attendu
unauthenticated
```

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/equipe | grep -F "Réservé à l'équipe"
test "$(curl -s -o /dev/null -w '%{http_code}' -H 'Accept: text/html' http://127.0.0.1:3000/equipe)" != 200
-->

Dans un navigateur, la même adresse mène à la page de connexion, puis revient à la page demandée.

```schema
Une demande arrive sur /equipe
La règle : cette page demande le rôle admin
La session : le cookie dit de qui il s'agit
Le rôle : cette personne l'a-t-elle ?
La fonction : elle est appelée seulement si tout est bon
```

## L'erreur classique : cacher le bouton

On croit souvent protéger une action en cachant son bouton. Mais l'adresse existe toujours, et `curl` n'a pas besoin de bouton.

> **Dans la vie.** Enlever la poignée d'une porte ne la ferme pas à clé.

Cacher un bouton reste une politesse : on ne propose pas ce qui sera refusé. Dans un gabarit, c'est `frame.has_role`. La vraie serrure est la règle de la route.

## Exercice : un lien pour l'équipe

Sur la page d'accueil, montrez un lien vers `/equipe`, seulement aux personnes qui ont le rôle `admin`.

1. Ouvrez `interface/templates/accueil.html`.
2. Employez `{% if frame.has_role("admin") %}` et `{% endif %}`.

<details>
<summary>Voir la solution</summary>

```html modifier interface/templates/accueil.html
   {% call ui::lien_bouton("/livraison", "Calculer la livraison", "secondaire") %}{% endcall %}
+  {% if frame.has_role("admin") %}{% call ui::lien_bouton("/equipe", "Équipe", "discret") %}{% endcall %}{% endif %}
```

Le lien est une politesse. Sans le rôle, taper l'adresse à la main ne donne toujours rien.

</details>

<!-- verifier
curl -sf -b ../moi.txt http://127.0.0.1:3000/ | grep -F 'href="/equipe"'
! curl -sf http://127.0.0.1:3000/ | grep -F 'href="/equipe"'
-->

## Ce qui est déjà fait pour vous

| Danger | Protection |
|---|---|
| La base est volée | Les mots de passe y sont illisibles, protégés par Argon2id |
| Quelqu'un essaie mille mots de passe | Cinq échecs par minute pour un compte |
| Un script de la page veut lire la session | Le cookie lui est caché |
| Un autre site envoie un formulaire à votre place | L'écriture est refusée |

La page « Mon compte » permet de changer de mot de passe et d'activer un code sur le téléphone.

## À retenir

1. L'identité dit qui vous êtes, le rôle dit ce que vous pouvez faire.
2. Un projet neuf a déjà ses comptes, ses pages de connexion et son administration.
3. La règle de la route protège, le bouton caché non.
4. Un mot de passe réel n'est jamais écrit dans le projet.
