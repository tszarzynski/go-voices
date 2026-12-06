// ⌘K (Ctrl+K elsewhere) opens the search, as the field in the sidebar
// says. Material already opens it on / and S.
document.addEventListener("keydown", (event) => {
  if (event.key.toLowerCase() !== "k" || !(event.metaKey || event.ctrlKey)) return;
  const toggle = document.getElementById("__search");
  if (!toggle || toggle.checked) return;
  event.preventDefault();
  toggle.checked = true;
  toggle.dispatchEvent(new Event("change"));
});
