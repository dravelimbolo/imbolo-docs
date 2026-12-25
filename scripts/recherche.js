// Filtre les leçons déjà affichées, sans tenir compte des accents.
const simplify = (text) =>
  text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

const field = document.querySelector("#mot");
const summary = document.querySelector("#bilan");
const list = document.querySelector("#resultats");
const missing = document.querySelector("#absent");
const items = [...document.querySelectorAll("#resultats li")];
const base = document.documentElement.dataset.base;

// Sans index, la recherche porte sur le texte visible.
const lessons = await fetch(`${base}index.json`)
  .then((response) => (response.ok ? response.json() : []))
  .catch(() => []);
const texts = items.map((item, index) => {
  const lesson = lessons[index];
  const parts = lesson ? [lesson.parcours, lesson.titre, lesson.resume, lesson.texte] : [item.textContent];
  return simplify(parts.join(" "));
});

const filter = () => {
  const words = simplify(field.value).split(/\s+/).filter(Boolean);
  let count = 0;
  items.forEach((item, index) => {
    const found = words.every((word) => texts[index].includes(word));
    item.hidden = !found;
    count += found;
  });
  list.hidden = count === 0;
  missing.hidden = count > 0;
  const plural = count > 1 ? "s" : "";
  summary.textContent = words.length === 0 ? "" : count === 0 ? "Aucune leçon trouvée. Essayez un mot plus court." : `${count} leçon${plural} trouvée${plural}`;
};

field.value = new URLSearchParams(location.search).get("q") ?? "";
field.addEventListener("input", filter);
filter();
