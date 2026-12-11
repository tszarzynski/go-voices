// A link over a picture (`.gv-video`) plays its YouTube video in the
// picture's place, at the picture's size; nothing loads from YouTube until
// it's clicked. Without scripts, the link opens the video on YouTube.
document.addEventListener("click", (event) => {
  const link = event.target.closest(".gv-video");
  if (!link) return;
  event.preventDefault();
  const frame = document.createElement("iframe");
  frame.className = "gv-video__frame";
  frame.src = `https://www.youtube-nocookie.com/embed/${link.dataset.video}?autoplay=1&rel=0`;
  frame.title = link.getAttribute("aria-label");
  frame.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
  frame.allowFullscreen = true;
  frame.style.height = `${link.offsetHeight}px`;
  link.replaceWith(frame);
  frame.focus();
});
