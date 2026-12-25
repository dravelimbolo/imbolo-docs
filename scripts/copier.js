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
    button.classList.add("copie");
    status.className = "discret";
    status.textContent = "Code copié.";
  } catch {
    select(code);
    status.className = "aide-copie";
    status.textContent = "Copie automatique indisponible. Le code est sélectionné : utilisez Ctrl+C, ⌘C ou le menu Copier.";
    return;
  }
  setTimeout(() => {
    button.textContent = "Copier";
    button.classList.remove("copie");
    status.textContent = "";
  }, DELAY);
};

for (const block of document.querySelectorAll("[data-copie]")) {
  const button = document.createElement("button");
  const status = document.createElement("p");
  button.type = "button";
  button.className = "copier";
  button.textContent = "Copier";
  status.className = "discret";
  status.setAttribute("role", "status");
  const code = block.querySelector("code");
  button.addEventListener("click", () => copy(code, button, status));
  block.querySelector("figcaption").append(button);
  block.append(status);
}
