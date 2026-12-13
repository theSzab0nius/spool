import { invoke } from "@tauri-apps/api/core";

const editor = document.querySelector<HTMLTextAreaElement>("#editor");

if (!editor) {
  throw new Error("Editor textarea was not found");
}

editor.addEventListener("keydown", (event: KeyboardEvent) => {
  if (event.key === "Tab") {
    event.preventDefault();
    editor.setRangeText("  ", editor.selectionStart, editor.selectionEnd, "end");
  }

});

const buildButton = document.querySelector<HTMLButtonElement>(".build-button");
const output = document.querySelector<HTMLPreElement>(".output");

if (!buildButton || !output) {
  throw new Error("Build button or output was not found");
}

buildButton.addEventListener("click", async () => {
  try {
    const result = await invoke<string>("build", { source: editor.value });
    output.textContent = result;
  } catch (error) {
    output.textContent = `Build failed: ${String(error)}`;
  }
});
