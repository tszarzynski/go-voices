// ⌘K (Ctrl+K elsewhere) opens the search, as the field in the sidebar
// says. Material already opens it on / and S.
document.addEventListener("keydown", (event) => {
  if (event.code !== "KeyK" || !(event.metaKey || event.ctrlKey)) return;
  const toggle = document.getElementById("__search");
  if (!toggle || toggle.checked) return;
  event.preventDefault();
  toggle.checked = true;
  toggle.dispatchEvent(new Event("change"));
});

// The field shows ⌘K; elsewhere than on a Mac, Ctrl K.
if (!/Mac|iPhone|iPad/.test(navigator.platform)) {
  document.querySelectorAll(".gv-brand__search kbd").forEach((kbd) => { kbd.textContent = "Ctrl K"; });
}
