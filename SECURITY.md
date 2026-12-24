# Politique de sécurité

## Signaler une vulnérabilité

Ne pas ouvrir d'issue publique. Utiliser le signalement privé de l'onglet Security du dépôt.

## Protections

1. Le site n'a ni compte, ni cookie, ni mesure d'audience, ni ressource externe.
2. Chaque page interdit les scripts et les styles écrits dans le HTML.
3. Les actions GitHub sont fixées par empreinte. Seule la mise en ligne peut écrire, et uniquement sur GitHub Pages.
4. Les dépendances sont auditées à chaque changement et chaque semaine.

## Limite connue

GitHub Pages ne permet pas de choisir les en-têtes HTTP. La politique de sécurité est donc dans une balise `meta`, qui ne peut pas empêcher l'affichage du site dans le cadre d'un autre site.
