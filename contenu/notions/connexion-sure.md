+++
titre = "Double authentification et connexion externe"
resume = "Demander le téléphone en plus du mot de passe, ou laisser Google, GitHub et GitLab reconnaître la personne."
minutes = 35
+++

## Deux clés valent mieux qu'une

Un mot de passe se devine, se vole, se réutilise d'un site à l'autre. Une deuxième preuve change tout.

> **Dans la vie.** Un coffre de banque s'ouvre avec deux clés, tenues par deux personnes. Voler une clé ne sert à rien.

| Preuve | Exemple |
|---|---|
| Ce que je sais | Mon mot de passe |
| Ce que je possède | Mon téléphone |

La **double authentification** demande les deux. Imbolo la fournit avec `fw add auth`, sans service extérieur et sans SMS.

## Comment un téléphone sans réseau connaît-il le code ?

```schema
Deux montres réglées ensemble
Secret : Imbolo en tire un et le montre en code QR
Téléphone : il le lit et le garde
Calcul : toutes les 30 secondes, chacun tire un code du secret et de l'heure
Accord : les deux codes sont égaux, c'est bien ce téléphone
```

> **Dans la vie.** Deux amis ont le même livre. Chaque jour, ils lisent le premier mot de la page du jour. Ils ont toujours le même mot, sans se parler.

Ces codes s'appellent **TOTP**. Toutes les applications de codes les connaissent. Si l'heure du téléphone est fausse, les codes le sont aussi : c'est la première chose à vérifier.

## L'activer

Lancez l'application, connectez-vous, ouvrez « Mon compte », puis « Activer la double authentification ». Trois écrans suivent : votre mot de passe, le code QR, puis dix codes de secours.

```bash serveur
fw serve
```

L'API fait la même chose en deux demandes. La première rend le secret :

```bash requete
curl -s -b ../lectrice.txt http://127.0.0.1:3000/api/v1/auth/double-authentification \
  -H 'Content-Type: application/json' -d '{"password":"une-lectrice-du-quartier"}' | tee ../secret.json
```

```text attendu
{"secret":"
otpauth://totp/
```

Rien n'a encore changé pour la connexion. Tant qu'un premier code n'est pas donné, le téléphone n'est pas exigé : on ne s'enferme pas dehors si le code QR a été mal lu.

La seconde demande donne ce premier code. Remplacez `123456` par celui du téléphone :

```bash
curl -s -b ../lectrice.txt http://127.0.0.1:3000/api/v1/auth/double-authentification/activation \
  -H 'Content-Type: application/json' -d '{"code":"123456"}'
```

<!-- verifier
cat > ../code.py <<'FIN'
import base64, hashlib, hmac, json, struct, sys, time
secret = json.load(open("../secret.json"))["secret"]
secret += "=" * (-len(secret) % 8)
heure = int(time.time()) // 30
somme = hmac.new(base64.b32decode(secret), struct.pack(">Q", heure), hashlib.sha1).digest()
debut = somme[-1] & 15
print(f"{(struct.unpack('>I', somme[debut:debut + 4])[0] & 0x7FFFFFFF) % 1000000:06}")
FIN
curl -sf -b ../lectrice.txt http://127.0.0.1:3000/api/v1/auth/double-authentification/activation -H 'Content-Type: application/json' -d "{\"code\":\"$(python3 -I ../code.py)\"}" | tee ../secours.json | grep recovery_codes
-->

La réponse contient `recovery_codes`, dix codes de secours. Ils ne seront **plus jamais** montrés.

> **Dans la vie.** On laisse un double de ses clés chez un voisin, pas sous le paillasson. Rangez les codes de secours ailleurs que dans le téléphone qu'ils remplacent.

## Se connecter ensuite

```bash requete
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/api/v1/auth/connexion -H 'Content-Type: application/json' \
  -d '{"email":"lectrice@example.org","password":"une-lectrice-du-quartier"}'
```

```text attendu
"code":"est obligatoire"
401
```

Le mot de passe est juste, et il ne suffit plus. Votre écran voit le champ `code` dans la réponse et le demande. On l'ajoute au même envoi : `"code":"123456"`.

<!-- verifier
secours=$(python3 -I -c 'import json; print(json.load(open("../secours.json"))["recovery_codes"][0])')
corps="{\"email\":\"lectrice@example.org\",\"password\":\"une-lectrice-du-quartier\",\"code\":\"$secours\"}"
curl -sf -c ../lectrice.txt http://127.0.0.1:3000/api/v1/auth/connexion -H 'Content-Type: application/json' -d "$corps" | grep '"id":2'
test "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:3000/api/v1/auth/connexion -H 'Content-Type: application/json' -d "$corps")" = 401
-->

| Règle | Pourquoi |
|---|---|
| Un code ne sert qu'une fois | Quelqu'un qui le lit par-dessus l'épaule arrive trop tard |
| Un code de secours aussi | Il disparaît après usage |
| La base garde l'empreinte des codes de secours | Lire la base ne les donne pas |
| Vingt codes faux par heure au plus, pour un compte | On ne peut pas essayer un million de codes, même depuis mille machines |
| L'activer ferme les autres sessions | Une session volée la veille ne sert plus |
| La retirer demande mot de passe **et** code | Un ordinateur laissé ouvert ne suffit pas |

Après vingt codes faux, ceux du téléphone sont suspendus pour une heure. Un code de secours ouvre toujours : il est trop long pour être deviné. Seule une personne qui connaît **déjà** le mot de passe peut provoquer cela. Le journal le signale : c'est le moment de changer ce mot de passe.

Le secret du téléphone, lui, est lisible dans la base : il faut le relire pour calculer. Protégez donc l'accès à la base et à ses sauvegardes.

## Se connecter avec un autre site

« Continuer avec Google » : vous confiez la première question, « qui est-ce ? », à un site qui connaît déjà la personne.

> **Dans la vie.** Une salle de sport accepte la carte d'étudiant. Elle ne vérifie pas les études : elle fait confiance à l'université, et vérifie que la carte est vraie.

```schema
L'aller et le retour
Départ : votre application envoie la personne chez le fournisseur
Accord : la personne s'y connecte et accepte
Retour : le fournisseur la renvoie avec un billet à usage unique
Échange : Imbolo présente ce billet et reçoit l'identité, de serveur à serveur
Entrée : il ouvre une session ordinaire
```

Votre application ne voit jamais le mot de passe Google. Le protocole s'appelle **OpenID Connect**. GitHub emploie son cousin, **OAuth 2.0**.

| Nom | À régler |
|---|---|
| `google`, `gitlab`, `github` | Identifiant et secret |
| Tout autre nom, comme `entreprise` | Les mêmes, plus l'adresse de l'émetteur |

### Les réglages

1. Chez le fournisseur, créez une « application » et donnez l'adresse de retour : `https://votre-site.fr/auth/externe/google/retour`.
2. Il vous remet un identifiant et un secret.
3. Donnez-les à l'application par l'environnement, jamais dans le code.

| Variable | Exemple |
|---|---|
| `FW_AUTH_PROVIDERS` | `google,entreprise` |
| `FW_PUBLIC_URL` | `https://votre-site.fr` |
| `FW_AUTH_GOOGLE_CLIENT_ID` | Donné par Google |
| `FW_AUTH_GOOGLE_CLIENT_SECRET` | Donné par Google |
| `FW_AUTH_ENTREPRISE_ISSUER` | `https://connexion.entreprise.fr` |

Avec de fausses valeurs, on peut déjà voir le bouton :

```bash serveur
FW_AUTH_PROVIDERS=google FW_PUBLIC_URL=http://127.0.0.1:3000 \
  FW_AUTH_GOOGLE_CLIENT_ID=essai FW_AUTH_GOOGLE_CLIENT_SECRET=essai fw serve
```

```bash requete
curl -s http://127.0.0.1:3000/api/v1/auth/externe
curl -s http://127.0.0.1:3000/auth/pages/connexion | grep -A 1 '/auth/externe/google'
```

```text attendu
["google"]
Continuer avec google
```

### Relier un compte existant

Une personne a déjà un compte avec un mot de passe. Un jour, elle clique sur « Continuer avec Google », avec la même adresse. Imbolo **refuse** de réunir les deux tout seul : quelqu'un d'autre pourrait contrôler cette adresse là-bas.

La personne se connecte d'abord à son compte, ouvre « Mon compte », puis choisit « Relier google ». Imbolo lui redemande son mot de passe, et le code du téléphone si elle en a un.

Pourquoi le redemander, puisqu'elle est déjà connectée ? Parce que Google ouvrira ensuite ce compte **sans** mot de passe. Imaginez un ordinateur laissé ouvert à la bibliothèque : un curieux y relierait son propre compte Google. Vous changeriez votre mot de passe, et il entrerait encore.

> **Dans la vie.** Pour faire un double de vos clés, être assis dans votre salon ne suffit pas. Le serrurier demande une preuve que vous êtes chez vous.

« Mon compte » montre aussi les fournisseurs déjà reliés, avec « Retirer google ». Regardez cette liste si vous pensez que quelqu'un est entré. Une personne arrivée par Google choisit d'abord un mot de passe, avec « Mot de passe oublié », avant de relier un autre fournisseur.

## L'erreur classique : tout faire reposer sur le fournisseur

Le jour où il est en panne ou ferme un compte, vos utilisateurs sont dehors. Gardez une autre entrée : un mot de passe, ou un deuxième fournisseur.

À savoir aussi : la connexion externe ne demande pas le code du téléphone. C'est au fournisseur de le faire.

## Exercice : que se passe-t-il ?

1. La lectrice perd son téléphone. Que fait-elle ?
2. Quelqu'un trouve son mot de passe. Peut-il entrer ? Peut-il retirer la double authentification ?
3. Elle a perdu son téléphone **et** ses codes de secours. Et maintenant ?

<details>
<summary>Voir la solution</summary>

1. Elle se connecte avec un code de secours, retire la double authentification avec un deuxième code, puis l'active sur le nouveau téléphone.
2. Non aux deux. Il lui faut un code dans les deux cas.
3. Rien, par elle-même, et c'est voulu : si une phrase suffisait, elle suffirait aussi au voleur. La personne qui gère la base doit vérifier son identité autrement, puis retirer la protection dans la base. Prévoyez cette procédure avant d'en avoir besoin.

</details>

## À retenir

1. Deux preuves différentes : ce que je sais, ce que je possède.
2. Les codes de secours se rangent loin du téléphone.
3. Un fournisseur externe confirme l'identité, sans vous donner de mot de passe.
4. Un compte existant ne se relie qu'à la demande de son propriétaire, avec son mot de passe.
