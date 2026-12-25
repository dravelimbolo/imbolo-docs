La réponse vient du texte, jamais du mot. Seul `texte` porte donc `'a`. L'appelant peut jeter le mot juste après et garder la phrase : le dernier test le vérifie.

Dans `surligner`, écrire `Vec<&'a str>` relie les phrases au texte d'origine plutôt qu'au surligneur. Elles restent valables même quand le surligneur a disparu.
