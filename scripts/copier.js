// Ajoute un bouton aux blocs de code. Sans script, le texte reste à sélectionner.
const DELAY = 2000;

const select = (code) => {
  const range = document.createRange();
  range.selectNodeContents(code);
  getSelection().removeAllRanges();
  getSelection().addRange(range);
};

const copy = async (code, button, status) => {
  try {
    await navigator.clipboard.writeText(code.textContent.trimEnd());
    button.textContent = "Copié";
    status.textContent = "Code copié.";
  } catch {
    select(code);
    status.textContent = "Copie automatique indisponible : le code est sélectionné, utilisez Ctrl+C ou ⌘C.";
    return;
  }
  setTimeout(() => {
    button.textContent = "Copier";
    status.textContent = "";
  }, DELAY);
};

for (const block of document.querySelectorAll("[data-copie]")) {
  const button = document.createElement("button");
  const status = document.createElement("p");
  button.type = "button";
  button.className = "copier";
  button.textContent = "Copier";
  status.className = "etat";
  status.setAttribute("role", "status");
  const code = block.querySelector("code");
  button.addEventListener("click", () => copy(code, button, status));
  block.append(button, status);
}
