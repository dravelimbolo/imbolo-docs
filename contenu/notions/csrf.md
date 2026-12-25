+++
titre = "Le formulaire et le jeton CSRF"
resume = "Comprendre l'attaque, savoir pourquoi vous n'avez aucun jeton à écrire, et voir Imbolo accepter ou refuser un envoi."
minutes = 25
+++

## La signature volée

> **Dans la vie.** Vous signez votre courrier sans tout relire. Quelqu'un glisse un chèque dans la pile. La signature est bien la vôtre, mais vous n'avez jamais voulu ce chèque.

Votre navigateur « signe » lui aussi : à chaque demande vers la bibliothèque, il joint votre cookie de session. Il le fait même si la demande vient d'une page qui n'a rien à voir.

```schema
L'attaque
Vous : connecté à la bibliothèque, dans un onglet
Un site piégé : ouvert dans un autre onglet
Son formulaire caché : part vers la bibliothèque
Votre navigateur : y joint votre cookie
```

L'application reçoit une demande avec une vraie session. Cette attaque s'appelle **CSRF**, pour *Cross-Site Request Forgery* : une demande fabriquée depuis un autre site.

## Où est le jeton ?

Beaucoup de sites placent un **jeton** dans chaque formulaire. Dans Imbolo, vous n'écrivez **rien**.

Un jeton est un numéro secret, caché dans la page. L'autre site ne peut pas le lire, donc il ne peut pas l'envoyer. Le procédé marche bien, mais un formulaire oublié n'est plus protégé, et une page restée ouverte trop longtemps est refusée.

Imbolo pose la question autrement : **d'où vient cette demande ?** Le navigateur l'écrit lui-même dans un en-tête, et une page n'a pas le droit de le changer.

> **Dans la vie.** Deux façons d'arrêter un faux courrier : demander un mot de passe secret à l'intérieur, ou regarder le cachet de la poste. Imbolo regarde le cachet.

```schema
Le contrôle, à chaque envoi
Le navigateur : écrit d'où part la demande
Imbolo : compare avec sa propre adresse
Même site : votre fonction reçoit le formulaire
Autre site : réponse 403, votre fonction ne commence pas
```

## Le voir

Reprenons le formulaire de la leçon précédente. Il ne contient aucun champ caché :

```bash serveur
fw serve
```

```bash requete
curl -s http://127.0.0.1:3000/proposition | grep -c 'type="hidden"' || true
```

```text attendu
0
```

Envoyons la même proposition trois fois. Seule l'origine change :

```bash requete
envoyer() {
  curl -s -o /dev/null -w "$1 : %{http_code}\n" http://127.0.0.1:3000/proposition \
    -H "$2" -d 'titre=Le fleuve&courriel=a@b.fr&confirmation=a@b.fr&pages=&rayon=1'
}
envoyer 'notre page' 'Sec-Fetch-Site: same-origin'
envoyer 'un autre site' 'Sec-Fetch-Site: cross-site'
envoyer 'une vieille version de navigateur' 'Origin: https://piege.example'
```

```text attendu
notre page : 303
un autre site : 403
une vieille version de navigateur : 403
```

`Sec-Fetch-Site` est l'en-tête des navigateurs récents. Les plus anciens n'envoient que `Origin`.

## La règle complète

Imbolo lit ces lignes dans l'ordre et s'arrête à la première qui convient :

| La demande | Réponse |
|---|---|
| Elle lit seulement : `GET`, `HEAD`, `OPTIONS` | Acceptée |
| `Origin` est dans votre liste de confiance | Acceptée |
| `Sec-Fetch-Site` vaut `same-origin` ou `none` | Acceptée. `none` : la personne a tapé l'adresse |
| `Sec-Fetch-Site` vaut `cross-site` ou `same-site` | Refusée. `same-site` : un autre sous-domaine |
| `Origin` est la même adresse que `Host` | Acceptée |
| `Origin` est différente | Refusée |
| Aucun des deux en-têtes | Acceptée : ce n'est pas un navigateur |

La dernière ligne surprend. Un programme comme `curl` n'a pas votre cookie : il ne peut donc voler la signature de personne. Il passe ce contrôle, puis il lui reste à se connecter comme tout le monde.

Une connexion WebSocket est contrôlée aussi, même si elle commence par `GET` : elle reste ouverte et reçoit des données.

## La deuxième barrière

Le cookie de session porte `SameSite=Lax`. Le navigateur ne le joint donc pas au formulaire d'un autre site. Si une barrière tombe, l'autre tient.

Cela donne une règle pour vous :

> Une adresse `GET` ne modifie **jamais** rien.

Un lien, une image ou un robot peuvent ouvrir une adresse `GET`. Ni le contrôle d'origine ni `SameSite=Lax` ne vous protègent dans ce cas.

| À éviter | À écrire |
|---|---|
| `.get("/livres/{id}/supprimer", …)` | `.delete("/livres/{id}", …)` dans l'API |
| Un lien « Supprimer » | Un petit formulaire `method="post"`, reçu par `.action(…)` |

## Autoriser un autre site à vous

Votre administration est sur `https://admin.exemple.fr` et doit écrire dans l'application. Nommez-la, sans joker :

```bash serveur
FW_TRUSTED_ORIGINS=https://admin.exemple.fr fw serve
```

```bash requete
for site in https://admin.exemple.fr https://piege.example; do
  curl -s -o /dev/null -w "$site : %{http_code}\n" http://127.0.0.1:3000/proposition \
    -H "Origin: $site" -H 'Sec-Fetch-Site: cross-site' \
    -d 'titre=Le fleuve&courriel=a@b.fr&confirmation=a@b.fr&pages=&rayon=1'
done
```

```text attendu
https://admin.exemple.fr : 303
https://piege.example : 403
```

Plusieurs adresses se séparent par des virgules. `*` est refusé au démarrage : il ouvrirait à tous.

Ce réglage accepte la demande. Il ne permet pas au JavaScript de l'autre site de lire la réponse : cela s'appelle **CORS**, et Imbolo ne l'ouvre pas. Le plus simple reste de tout servir à la même adresse.

## Et React, Vue, Angular, Swagger ?

Rien à faire non plus. Le client est servi sous `/app/`, Swagger sous `/docs` : la même adresse que l'API, donc `same-origin`. En développement, le port 5173 transmet les demandes en gardant l'adresse du navigateur, et le contrôle passe.

## L'erreur classique : croire que CSRF protège de tout

| Problème | Protégé par |
|---|---|
| Un autre site envoie un formulaire | Le contrôle d'origine |
| Un texte contient du JavaScript | Les gabarits et la politique de contenu |
| Une personne connectée ouvre la fiche d'une autre | **Vous**, dans le service |
| Un mot de passe deviné | La limite des essais et le second facteur |

La leçon sur [la sécurité](/notions/securite/) prend ces attaques une par une.

## Exercice : le lien qui efface

Un collègue écrit cette route. Un visiteur mécontent publie sur un forum une image dont l'adresse est `https://bibliotheque.example/livres/3/effacer`. Que se passe-t-il quand l'administratrice, connectée, lit le forum ?

```rust
.page("/livres/{id}/effacer", Access::Role("admin"), effacer)
```

<details>
<summary>Voir la solution</summary>

`page` répond à `GET`, donc Imbolo ne contrôle pas l'origine. Pour une image, `SameSite=Lax` retient le cookie, et l'attaque échoue. Mais un simple **lien** suffit : si l'administratrice clique, le cookie part, et le livre 3 disparaît.

La correction tient en deux routes :

```rust
.page("/livres/{id}/effacer", Access::Role("admin"), confirmer)
.action("/livres/{id}/effacer", Access::Role("admin"), effacer)
```

La première montre « Voulez-vous vraiment effacer ? ». La seconde reçoit le formulaire et efface. C'est exactement ce que `fw generate resource` écrit pour vous.

</details>

## À retenir

1. CSRF : un autre site se sert de votre session.
2. Imbolo vérifie d'où vient l'envoi. Aucun jeton à écrire, aucun à oublier.
3. Une adresse `GET` ne modifie jamais rien.
4. Un autre site à vous se déclare dans `FW_TRUSTED_ORIGINS`.
