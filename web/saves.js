addToLibrary({
  lp_screen_pixels(axis) {
    const viewport = globalThis.gizletViewport;
    if (viewport) return axis === 0 ? viewport.pixelWidth : viewport.pixelHeight;
    const canvas = document.querySelector("#canvas");
    const size = axis === 0 ? canvas.clientWidth : canvas.clientHeight;
    return Math.max(1, Math.round(size * (globalThis.devicePixelRatio || 1)));
  },
  lp_restore_save__deps: ["$FS"],
  lp_restore_save() {
    try {
      const storage = globalThis.gizletInput?.storage;
      if (!storage) return;
      FS.mkdirTree("/save");
      const files = ["settings.txt", "slot1.txt", "slot2.txt", "slot3.txt"];
      for (const file of files) {
        const key = `io.github.li3g.littleprince.${file.replace(/\.txt$/, "")}.v1`;
        const value = storage.getItem(key);
        if (value !== null) FS.writeFile(`/save/${file}`, value);
      }
    } catch (error) {
      console.warn("Could not restore Little Prince saves", error.message);
    }
  },
  lp_flush_save__deps: ["$FS"],
  lp_flush_save(index) {
    try {
      const files = ["settings.txt", "slot1.txt", "slot2.txt", "slot3.txt"];
      const file = files[index];
      if (!file) return 0;
      const key = `io.github.li3g.littleprince.${file.replace(/\.txt$/, "")}.v1`;
      globalThis.gizletInput.storage.setItem(key, FS.readFile(`/save/${file}`, { encoding: "utf8" }));
      return 1;
    } catch {
      return 0;
    }
  },
  lp_remove_save(index) {
    try {
      const files = ["settings.txt", "slot1.txt", "slot2.txt", "slot3.txt"];
      const file = files[index];
      if (!file) return 0;
      const key = `io.github.li3g.littleprince.${file.replace(/\.txt$/, "")}.v1`;
      globalThis.gizletInput.storage.removeItem(key);
      return 1;
    } catch {
      return 0;
    }
  },
});
