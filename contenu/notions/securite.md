+++
titre = "La sécurité, protection par protection"
resume = "Chaque attaque courante expliquée simplement, ce qu'Imbolo fait déjà, et ce qui reste de votre côté."
minutes = 60
+++

## Fermer avant d'ouvrir

> **Dans la vie.** Une maison neuve est livrée avec des serrures. Vous n'avez pas à y penser. Mais laisser la clé sur la porte reste possible.

Imbolo active ses protections sans réglage. Cette page dit ce qu'elles arrêtent, et ce qu'elles n'arrêtent pas.

```schema
Les contrôles, dans l'ordre
Le débit : pas trop de demandes à la fois
L'origine : pas un autre site à votre place
La taille : pas un colis démesuré
Le droit : la règle de la route
Les champs : les bonnes valeurs
Votre code : il commence seulement ici
```

Une demande refusée s'arrête là : elle n'atteint jamais votre fonction.

```bash serveur
fw serve
```

## Un autre site agit à votre place

Vous êtes connecté à la bibliothèque. Dans un autre onglet, un site piégé envoie un formulaire vers elle. Votre navigateur y joint votre cookie. C'est l'attaque **CSRF**.

> **Dans la vie.** Quelqu'un glisse un chèque dans votre pile de courrier à signer. La signature est bien la vôtre.

Le navigateur indique toujours d'où vient une demande, et une page ne peut pas mentir là-dessus :

```bash requete
curl -s -b ../moi.txt -X DELETE -H 'Sec-Fetch-Site: cross-site' \
  http://127.0.0.1:3000/api/v1/catalogue/etiquettes/1
```

```text attendu
requête envoyée par un autre site
```

Vous n'avez donc aucun jeton caché à placer dans vos formulaires. La leçon [Le formulaire et le jeton CSRF](/notions/csrf/) montre la règle complète.

## Laisser lire un autre site : CORS

Votre application est à l'adresse `api.exemple.fr`, et ses écrans à `admin.exemple.fr`. Pour le navigateur, ce sont deux sites différents. Il refuse donc que le second lise les réponses du premier.

> **Dans la vie.** Le facteur ne remet pas votre courrier au voisin, même s'il le demande poliment. Il faut une procuration à son nom.

Cette procuration s'appelle **CORS**. Elle nomme les sites de confiance, un par un :

```bash serveur
FW_TRUSTED_ORIGINS=https://admin.exemple.fr fw serve
```

```bash requete
for site in https://admin.exemple.fr https://ailleurs.example; do
  echo "$site : $(curl -s -D - -o /dev/null -H "Origin: $site" http://127.0.0.1:3000/api/v1/auth/inscription | grep -ic 'access-control-allow-origin')"
done
```

```text attendu
https://admin.exemple.fr : 1
https://ailleurs.example : 0
```

Le premier reçoit l'autorisation, le second non : son navigateur jettera la réponse. L'écriture `*`, « tout le monde », empêche l'application de démarrer. Un site de confiance agit avec la session de la personne : n'y mettez que les vôtres.

Sans ce réglage, personne d'autre ne lit rien. C'est le bon choix si vos écrans et votre API ont la même adresse.

```bash serveur
fw serve
```

## Un texte devient du code

Une personne écrit `<script>…</script>` dans un titre. Si la page le recopie tel quel, le script s'exécute chez tous les visiteurs. C'est l'attaque **XSS**.

| Barrière | Rôle |
|---|---|
| Les gabarits | Transforment `<` en texte inoffensif |
| La politique de contenu | Interdit au navigateur tout script écrit dans la page |
| Le cookie `HttpOnly` | Même un script ne peut pas lire la session |

```bash requete
curl -s -D - -o /dev/null http://127.0.0.1:3000/hall | grep -iE 'content-security|nosniff|x-frame'
```

```text attendu
default-src 'self'
nosniff
DENY
```

`default-src 'self'` veut dire : « n'accepte que les fichiers de ce site ». C'est pour cela qu'un style écrit dans la page, ou un script pris ailleurs, ne marche pas. Ce n'est pas une panne. Mettez vos styles et vos scripts dans des fichiers.

Le filtre `|safe` retire la première barrière. Ne l'employez jamais sur un texte écrit par une personne.

## Un texte devient une requête

`'; DROP TABLE livres` dans un champ de recherche : c'est l'**injection SQL**. L'ORM envoie les valeurs à part de la requête. Elles restent du texte. Le danger revient si vous collez vous-même un texte dans du SQL avec `format!`.

## Une page cachée dans une autre

Un site piégé affiche votre application dans un cadre invisible, sous un bouton « Gagner un cadeau ». La personne croit cliquer sur le cadeau, et clique sur « Supprimer ». C'est le **détournement de clic**, ou *clickjacking*.

Imbolo interdit à tout autre site d'afficher vos pages dans un cadre. Cette interdiction voyage dans un **en-tête**, une consigne donnée au navigateur avec chaque réponse :

| En-tête | Consigne |
|---|---|
| `Content-Security-Policy` | N'exécute que les fichiers de ce site, et n'envoie les formulaires qu'à lui |
| `X-Frame-Options` | N'affiche jamais cette page dans un cadre |
| `X-Content-Type-Options` | Ne devine pas le type d'un fichier : une image reste une image |
| `Referrer-Policy` | Ne dis pas aux autres sites quelle page la personne lisait |
| `Cross-Origin-Opener-Policy` | Un autre onglet ne peut pas piloter celui-ci |
| `Permissions-Policy` | Pas de caméra, de micro ni de position |
| `Strict-Transport-Security`, en ligne | Reviens toujours en HTTPS, pendant un an |

Si votre application a besoin de la caméra, la route concernée peut répondre avec sa propre valeur : Imbolo ne remplace pas un en-tête déjà présent.

## Un mot de passe deviné

Un programme essaie mille mots de passe à la minute. Un autre essaie ceux volés sur un autre site.

```schema
Ce qui l'arrête
Douze caractères au moins : trop de combinaisons à essayer
Cinq échecs par minute : pour un même compte
Vingt échecs par minute : pour une même adresse réseau
Le second facteur : le mot de passe seul ne suffit plus
```

```bash requete
for i in $(seq 7); do
  curl -s -o /dev/null -w '%{http_code} ' http://127.0.0.1:3000/api/v1/auth/connexion \
    -H 'Content-Type: application/json' -d '{"email":"cible@example.org","password":"un essai au hasard"}'
done
```

```text attendu
401 401 401 401 401 429 429
```

Le compte « cible » n'existe même pas, et rien ne le révèle : ni le message, ni la durée du calcul. Sinon, un curieux saurait qui est inscrit chez vous.

> **Dans la vie.** Un bon gardien ne dit pas « monsieur Mba est absent ». Il dit « je ne peux pas vous renseigner ».

| Si la base est volée | Le voleur trouve |
|---|---|
| Les mots de passe | Des empreintes Argon2id, lentes à attaquer une par une |
| Les sessions | Des empreintes aussi. Elles n'ouvrent rien |

Changer son mot de passe ferme toutes les sessions ouvertes, y compris celle du voleur.

## Trop, trop gros, trop long

```bash requete
head -c 2000000 /dev/zero | curl -s -o /dev/null -w '%{http_code}\n' \
  -H 'Content-Type: application/json' --data-binary @- http://127.0.0.1:3000/api/v1/auth/connexion
```

```text attendu
413
```

Un envoi peut aussi être petit et coûter cher. Un formulaire de 100 000 champs minuscules passe sous la limite de taille, mais les ranger un par un occuperait le serveur. Imbolo compte les champs et s'arrête à 2 000 :

```bash requete
python3 -c "print('&'.join(['a=1'] * 100000), end='')" > ../champs.txt
curl -s -w '\n%{http_code}\n' --data-binary @../champs.txt http://127.0.0.1:3000/api/v1/auth/connexion
```

```text attendu
trop de champs
422
```

> **Dans la vie.** Un colis léger qui contient mille enveloppes à trier. Le poids est bon, le temps perdu ne l'est pas.

Voyons aussi le débit, avec une limite très basse pour l'essai :

```bash serveur
FW_RATE_LIMIT=2 fw serve
```

```bash requete
for i in $(seq 12); do curl -s -o /dev/null -w '%{http_code} ' http://127.0.0.1:3000/hall; done
```

```text attendu
200
429
```

> **Dans la vie.** Le guichet sert tout le monde. Il ne laisse pas une seule personne poser mille questions pendant que la file attend.

| Limite | Au départ | Réglage |
|---|---|---|
| Taille d'une demande | 1 Mio | `FW_BODY_LIMIT`, en octets |
| Champs d'un formulaire | 2 000 | Aucun |
| Taille d'un fichier | 5 Mio | `FW_FILE_LIMIT`, en octets |
| Durée | 30 secondes | `FW_TIMEOUT`, en secondes |
| Demandes par seconde et par client | 50, le double en pointe | `FW_RATE_LIMIT`, `0` pour l'enlever |
| Échecs de connexion par adresse | 20 par minute | `FW_LOGIN_LIMIT` |
| Inscriptions par adresse | 20 par minute | `FW_LOGIN_LIMIT` |
| Codes du téléphone faux, par compte | 20 par heure | Aucun |
| Connexions ouvertes en continu | 1 000, et 20 par client | `FW_SOCKET_LIMIT`, `FW_SOCKET_LIMIT_PER_CLIENT` |

## Une foule envoyée exprès : DDoS

Une **attaque par déni de service** ne vole rien. Elle occupe toutes les places pour que les vraies personnes n'entrent plus. Quand elle vient de milliers de machines à la fois, on l'appelle **DDoS**.

> **Dans la vie.** Mille personnes entrent dans une petite boulangerie sans rien acheter. Le pain est là, le boulanger aussi, mais les clients restent dehors.

```schema
Trois façons d'occuper la place
Beaucoup : des milliers de demandes par seconde
Longtemps : une demande envoyée lettre par lettre
Partout : les deux, depuis des milliers de machines
```

| Façon | Réponse d'Imbolo | Réglage |
|---|---|---|
| Beaucoup, depuis une machine | 429 au-delà du débit | `FW_RATE_LIMIT` |
| Trop de demandes en même temps | 503, « revenez dans un instant » | `FW_REQUEST_LIMIT`, `FW_REQUEST_LIMIT_PER_CLIENT` |
| Trop de connexions d'une machine | Les suivantes sont fermées aussitôt | `FW_CONNECTION_LIMIT_PER_CLIENT` |
| Des en-têtes envoyés trop lentement | Fermeture après 75 secondes | `FW_HEADER_TIMEOUT` |

Soyons honnêtes : aucun programme n'arrête seul une attaque venue de milliers de machines. Elle remplit la route avant d'arriver à la porte. Il faut alors un service placé devant l'application, chez votre hébergeur ou un spécialiste. Imbolo arrête les petites attaques, et empêche une seule machine de tout bloquer.

## Votre propre contrôle : un middleware

Un **middleware** est une étape que traversent toutes les demandes, avant et après votre fonction.

> **Dans la vie.** Le portique de l'aéroport. Chaque voyageur y passe, quel que soit son vol.

```schema
La place du vôtre
Les protections d'Imbolo : débit, origine, taille
Votre middleware : il voit seulement les demandes admises
La règle de la route : le droit d'entrer
Votre fonction : la réponse
```

Écrivons-en un qui mesure le temps de chaque réponse. Il emploie `axum`, la bibliothèque web sur laquelle repose Imbolo :

```bash execute
cargo add axum --manifest-path app/Cargo.toml
```

```rust modifier app/src/main.rs
+use axum::extract::Request;
+use axum::middleware::{self, Next};
+use axum::response::Response;
+
+async fn chronometre(request: Request, next: Next) -> Response {
+    let debut = std::time::Instant::now();
+    let mut response = next.run(request).await;
+    if let Ok(duree) = debut.elapsed().as_millis().to_string().parse() {
+        response.headers_mut().insert("x-duree-ms", duree);
+    }
+    response
+}
+
 #[tokio::main]
 async fn main() -> std::io::Result<()> {
-    imbolo_runtime::server::serve(wiring::application().await?).await
+    let mut app = wiring::application().await?;
+    app.public = app.public.layer(middleware::from_fn(chronometre));
+    imbolo_runtime::server::serve(app).await
 }
```

| Morceau | Ce qu'il fait |
|---|---|
| `request: Request` | La demande, quelle que soit son adresse |
| `next.run(request).await` | Laisse passer, et attend la réponse. Sans cette ligne, personne n'entre |
| `debut.elapsed().as_millis()` | Le temps passé, en millièmes de seconde |
| `headers_mut().insert(…)` | Écrit ce temps dans un en-tête de la réponse |
| `app.public.layer(…)` | Entoure toutes les routes publiques avec cette étape |

```bash serveur
fw serve
```

```bash requete
curl -s -D - -o /dev/null http://127.0.0.1:3000/hall | grep -i x-duree-ms
```

```text attendu
x-duree-ms
```

Il ne peut pas retirer les protections : elles l'entourent.

```bash execute
cargo fmt --all
fw check --only format,architecture,lint
git add --all
git commit --quiet --message "Mesurer le temps des réponses"
```

## Derrière un serveur frontal

En ligne, un autre programme reçoit les visiteurs et s'occupe de HTTPS. Pour votre application, toutes les demandes viennent alors de lui : une seule limite pour tout le monde !

Donnez son adresse dans `FW_TRUSTED_PROXIES`. Imbolo lira alors le vrai client dans `X-Forwarded-For`. Sans ce réglage, il ignore cet en-tête, car n'importe qui peut l'écrire.

## Une faille dans une bibliothèque

Votre code est bon, mais il emploie des centaines de paquets écrits par d'autres.

| Commande | Effet |
|---|---|
| `fw check --only audit` | Cherche les failles connues dans vos dépendances |
| `fw sbom` | Écrit la liste complète de ce que contient l'application |

> **Dans la vie.** La liste des ingrédients sur un paquet. Le jour où l'un d'eux est rappelé, vous savez tout de suite si vous en avez.

Relancez l'audit régulièrement, même sans rien changer : une faille peut être découverte demain dans le code d'hier.

## Les secrets

| À faire | À ne pas faire |
|---|---|
| Les donner par l'environnement | Les écrire dans le code |
| Un fichier `.env` sur votre machine, déjà ignoré par Git | Le joindre à un message |
| Un secret différent en ligne et chez vous | Réutiliser le même partout |

Sur votre machine, `fw serve` ne lit pas `.env` tout seul. Chargez-le dans le terminal avant de lancer l'application : `set -a; . ./.env; set +a`.

Un secret envoyé dans Git est un secret perdu, même supprimé ensuite : l'historique le garde. Il faut le **changer**, pas l'effacer.

## Danger par danger

| Danger | Protection | Active sans rien faire ? |
|---|---|---|
| Un autre site agit à votre place | Contrôle de l'origine, cookie `SameSite=Lax` | Oui |
| Du code dans un texte | Gabarits, politique de contenu | Oui |
| Du SQL dans un texte | Valeurs à part, avec l'ORM | Oui |
| Un champ glissé dans l'envoi, comme `admin=true` | Refusé par l'API, ignoré par les formulaires | Oui, dans le code créé par `fw` |
| Une page dans un cadre | En-têtes | Oui |
| Un cookie lu par un script, ou envoyé sans chiffrement | `HttpOnly`, `Secure`, préfixe `__Host-` | Oui. Les deux derniers en ligne |
| Un mot de passe deviné | Longueur, limites, second facteur | Oui, sauf le second facteur, choisi par la personne |
| Une base volée | Empreintes | Oui |
| Une route oubliée | La règle d'accès est obligatoire | Oui |
| Un envoi énorme, lent ou répété | Taille, durée, débit, connexions | Oui |
| Une attaque depuis des milliers de machines | Un service placé devant l'application | **Non** |
| Un autre site lit vos données | Rien n'est permis sans `FW_TRUSTED_ORIGINS` | Oui |
| Une redirection vers un site piégé | Seule une adresse du site est acceptée après la connexion | Oui |
| Un détail technique dans une erreur | Il va au journal, pas à l'écran | Oui |
| Un secret dans le journal | Ni paramètres ni en-têtes n'y sont écrits | Oui, pour les demandes |
| Une faille dans un paquet | `fw check --only audit` | À lancer |
| Un faux nom de site dans la demande (`Host`) | Le proxy ne répond qu'à votre domaine | Oui avec le déploiement fourni. **Non** avec un autre proxy : réglez-le ainsi |
| Un second accès ajouté à un compte resté ouvert | Mot de passe et code demandés pour relier un fournisseur | Oui |
| Une réponse gardée par un cache partagé | `Cache-Control: no-store` sur l'API | Oui |
| La fiche d'une autre personne | Une règle dans le service | **Non** |

## Ce qui reste de votre côté

| Sujet | Pourquoi Imbolo ne peut pas le faire |
|---|---|
| Choisir la bonne règle d'accès | Il ne sait pas qui doit voir quoi |
| Décider si [chacun peut s'inscrire](/notions/comptes/) | Un outil interne et un site public n'ont pas la même réponse |
| Vérifier que la fiche appartient à la personne | C'est une règle de votre métier |
| HTTPS | Le serveur frontal s'en charge |
| Sauvegarder la base, et essayer la restauration | Cela dépend de votre hébergement |
| Chercher des virus dans les fichiers reçus | Il faut un antivirus |
| Mettre à jour | Une correction ne protège que ceux qui l'installent |

## Dix minutes avant d'ouvrir au public

1. Ouvrez chaque adresse importante dans une fenêtre privée. Que voit un inconnu ?
2. Connectez-vous avec un compte sans rôle, puis tapez l'adresse d'une page d'administration.
3. Avec ce même compte, changez le numéro dans l'adresse d'une fiche qui n'est pas la sienne.
4. Lancez `fw check`, audit compris.
5. Vérifiez que `/docs` répond 404, sauf si vous l'avez voulu.
6. Activez le second facteur sur les comptes administrateurs.
7. Restaurez une sauvegarde, pour de vrai, sur une autre machine.

L'étape 3 trouve plus de failles que toutes les autres.

## L'erreur classique : `FW_DEVELOPMENT=1` en ligne

« Cela marche chez moi avec ce réglage. » Il retire justement les exigences liées à HTTPS et ouvre `/docs`. `fw serve` le pose pour vous sur votre machine. Il n'a rien à faire en ligne.

## Exercice : trouver la faille

Une page affiche une facture. Que peut faire une personne mal intentionnée, et comment l'empêcher ?

```rust
.get("/factures/{id}", Access::Authenticated, facture)

async fn facture(State(service): Service, Path(id): Path<i64>) -> Result<Json<Facture>> {
    Ok(Json(service.find(id).await?))
}
```

<details>
<summary>Voir la solution</summary>

Il faut être connecté, mais n'importe qui peut lire **toutes** les factures en changeant le numéro : 1, 2, 3.

```rust
async fn facture(
    State(service): Service,
    personne: Identity,
    Path(id): Path<i64>,
) -> Result<Json<Facture>> {
    Ok(Json(service.find_for(id, personne.id).await?))
}
```

`find_for` cherche une facture qui a ce numéro **et** ce propriétaire. Sinon, elle répond « introuvable ». Aucune protection automatique ne peut deviner cette règle : c'est la première question à se poser sur chaque adresse qui contient un numéro.

</details>

## À retenir

1. Les protections sont actives sans réglage. Les retirer demande un geste.
2. Un texte reçu reste du texte : dans la page, dans la requête, partout.
3. Pour chaque adresse avec un numéro : à qui appartient cette fiche ?
4. Un secret qui a fui se change, il ne s'efface pas.
