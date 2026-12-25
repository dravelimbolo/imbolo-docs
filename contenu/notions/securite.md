+++
titre = "La sécurité, protection par protection"
resume = "Chaque attaque courante expliquée simplement, ce qu'Imbolo fait déjà, et ce qui reste de votre côté."
minutes = 40
+++

## Fermer avant d'ouvrir

> **Dans la vie.** Une maison neuve est livrée avec des serrures. Vous n'avez pas à y penser. Mais laisser la clé sur la porte reste possible.

Imbolo active ses protections sans réglage. Cette page dit ce qu'elles arrêtent, et ce qu'elles n'arrêtent pas.

```schema
Les contrôles, dans l'ordre
Le débit : pas trop de demandes à la fois
La taille : pas un colis démesuré
L'origine : pas un autre site à votre place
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

Vous n'avez donc aucun jeton caché à placer dans vos formulaires. Si un autre site à vous doit écrire, nommez-le dans `FW_TRUSTED_ORIGINS`.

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

## Trop, trop gros, trop long

```bash requete
head -c 2000000 /dev/zero | curl -s -o /dev/null -w '%{http_code}\n' \
  -H 'Content-Type: application/json' --data-binary @- http://127.0.0.1:3000/api/v1/auth/connexion
```

```text attendu
413
```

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
| Taille d'un fichier | 5 Mio | `FW_FILE_LIMIT`, en octets |
| Durée | 30 secondes | `FW_TIMEOUT`, en secondes |
| Demandes par seconde et par client | 50, le double en pointe | `FW_RATE_LIMIT`, `0` pour l'enlever |
| Échecs de connexion par adresse | 20 par minute | `FW_LOGIN_LIMIT` |
| Connexions ouvertes en continu | 1 000, et 20 par client | `FW_SOCKET_LIMIT`, `FW_SOCKET_LIMIT_PER_CLIENT` |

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

## Ce qui reste de votre côté

| Sujet | Pourquoi Imbolo ne peut pas le faire |
|---|---|
| Choisir la bonne règle d'accès | Il ne sait pas qui doit voir quoi |
| Vérifier que la fiche appartient à la personne | C'est une règle de votre métier |
| HTTPS | Le serveur frontal s'en charge |
| Sauvegarder la base, et essayer la restauration | Cela dépend de votre hébergement |
| Chercher des virus dans les fichiers reçus | Il faut un antivirus |
| Mettre à jour | Une correction ne protège que ceux qui l'installent |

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
