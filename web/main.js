import init from "./pkg/scrap_yard_game.js";

const boot = document.querySelector("#boot");

try {
  await init();
  boot?.remove();
} catch (error) {
  console.error("Rustbelt Auto Salvage failed to start:", error);
  if (boot) {
    boot.classList.add("error");
    boot.innerHTML = "<span>GAME STARTUP FAILED — check the browser console.</span>";
  }
}
