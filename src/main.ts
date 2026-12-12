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
