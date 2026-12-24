#!/bin/bash
# Exécute les commandes des leçons, dans l'ordre, sur un projet neuf.
#
# Seuls les blocs « bash execute », « bash installation » et « bash serveur » sont joués.
# INSTALLER=non garde la commande fw déjà présente.
set -euo pipefail

depot=$(cd "$(dirname "$0")/.." && pwd)
travail=$(mktemp -d)
serveur=""
arreter() {
  [[ -z $serveur ]] || kill -- "-$serveur" 2>/dev/null || true
  rm -rf "$travail"
}
trap arreter EXIT

# Blocs d'une leçon portant ce rôle, sans leurs délimiteurs.
blocs() {
  awk -v debut="^\`\`\`$2\$" '$0 ~ debut { dedans = 1; next } /^```$/ { dedans = 0 } dedans' "$1"
}

revision=$(sed -n 's/^imbolo-runtime .*rev = "\([0-9a-f]*\)".*/\1/p' "$depot/site/Cargo.toml")
imbolo=$(sed -n 's/^imbolo = "\(.*\)"/\1/p' "$depot/site.toml")

echo "Leçon : écrire un premier programme"
cd "$travail"
blocs "$depot/contenu/rust/premier-programme.md" "bash execute" > rust.sh
bash -euo pipefail rust.sh | tee rust.txt
grep -qx "Hello, world!" rust.txt

echo "Leçon : créer son premier projet"
if [[ ${INSTALLER:-oui} == oui ]]; then
  blocs "$depot/contenu/commun/installer.md" "bash installation" \
    | sed "s|{{imbolo}}|$imbolo|; s|{{revision}}|$revision|" > installer.sh
  bash -euo pipefail installer.sh
fi
lecon="$depot/contenu/imbolo/premier-projet.md"
blocs "$lecon" "bash execute" > projet.sh
controle=$(grep '^fw check' projet.sh)
grep -v '^fw check' projet.sh > creation.sh
bash -euo pipefail creation.sh

cd ma-boutique
page=interface/templates/accueil.html
solution=$(blocs "$lecon" "html solution")
grep -q '<h1>' "$page"
SOLUTION=$solution perl -pi -e 's/^(\s*)<h1>.*/$1$ENV{SOLUTION}/' "$page"

echo "Page modifiée par l'exercice"
$controle
# Un groupe à part : arrêter fw arrête aussi l'application qu'il a lancée.
setsid bash -c "$(blocs "$lecon" "bash serveur")" > ../serveur.txt 2>&1 &
serveur=$!
for _ in $(seq 300); do
  if curl -sf http://127.0.0.1:3000/ | grep -qF "$solution"; then
    echo "Toutes les commandes des leçons fonctionnent."
    exit 0
  fi
  sleep 1
done
cat ../serveur.txt
exit 1
