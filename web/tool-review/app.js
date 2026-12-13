/* Local review decisions only. This page never modifies Polymath or contacts a server. */
(() => {
  "use strict";
  const STORAGE_KEY = "polymath.tool-review.decisions.v1";
  const THEME_KEY = "polymath.tool-review.theme.v1";
  const KIND = "polymath-tool-review";
  const STATES = new Set(["pending", "keep", "reject"]);
  const FORBIDDEN_KEYS = new Set(["__proto__", "prototype", "constructor"]);
  const MAX_IMPORT_BYTES = 1024 * 1024;

  function start() {
    const ids = ["categories", "search", "status-filter", "sort", "tools", "result-count",
      "section-title", "summary", "progress", "progress-label", "storage-status", "announcement",
      "undo", "clear-filters", "export-json", "export-csv", "import-file", "keep-visible",
      "reject-visible", "confirm-dialog", "confirm-title", "confirm-description", "confirm-apply", "confirm-cancel"];
    const ui = Object.fromEntries(ids.map(id => [id, document.getElementById(id)]));
    if (ids.some(id => !ui[id])) {
      if (ui.announcement) ui.announcement.textContent = "The review page could not start: a required control is missing. Reload the complete page.";
      return;
    }
    const announce = message => { ui.announcement.textContent = message; };
    const element = (tag, className, text) => {
      const node = document.createElement(tag);
      if (className) node.className = className;
      if (text !== undefined) node.textContent = text;
      return node;
    };
    let tools;
    try {
      if (!Array.isArray(window.TOOL_CATALOGUE) || window.TOOL_CATALOGUE.length !== 548) throw new Error();
      const seen = new Set();
      tools = window.TOOL_CATALOGUE.map((tool, index) => {
        if (!tool || typeof tool !== "object" || Array.isArray(tool)
          || !["id", "name", "category", "description"].every(key => typeof tool[key] === "string")
          || !tool.id || !tool.name.trim() || !tool.category.trim() || seen.has(tool.id)
          || FORBIDDEN_KEYS.has(tool.id)) throw new Error();
        seen.add(tool.id);
        return Object.freeze({ id: tool.id, name: tool.name, category: tool.category,
          description: tool.description, index });
      });
    } catch {
      announce("The complete 548-tool catalogue could not be loaded. Keep this page beside its catalogue file and reload.");
      ui["storage-status"].textContent = "Review unavailable; stored choices were not changed.";
      return;
    }

    const byId = new Map(tools.map(tool => [tool.id, tool]));
    const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
    const categories = [...new Set(tools.map(tool => tool.category))].sort(collator.compare);
    const normalize = value => value.normalize("NFKD").replace(/[\u0300-\u036f]/g, "").toLocaleLowerCase();
    const searchable = new Map(tools.map(tool => [tool.id,
      normalize([tool.name, tool.category, tool.description, tool.id].join(" "))]));
    let decisions = new Map(tools.map(tool => [tool.id, "pending"]));
    let category = null;
    let visible = [];
    let undoBatch = null;
    let confirmation = null;
    let importGeneration = 0;
    let storageAvailable = true;

    function snapshot() {
      return { schemaVersion: 1, kind: KIND, catalogueCount: tools.length,
        exportedAt: new Date().toISOString(),
        decisions: tools.map(tool => ({ id: tool.id, name: tool.name, category: tool.category,
          state: decisions.get(tool.id) })) };
    }
    function plainObject(value) {
      return value !== null && typeof value === "object" && !Array.isArray(value)
        && Object.getPrototypeOf(value) === Object.prototype;
    }
    function keysExactly(value, required) {
      return plainObject(value) && Object.keys(value).length === required.length
        && required.every(key => Object.hasOwn(value, key));
    }
    function parseImport(text) {
      if (typeof text !== "string" || new TextEncoder().encode(text).byteLength > MAX_IMPORT_BYTES)
        throw new Error("The review file must be no larger than 1 MiB.");
      let value;
      try {
        value = JSON.parse(text.replace(/^\uFEFF/, ""), (key, item) => {
          if (FORBIDDEN_KEYS.has(key)) throw new Error();
          return item;
        });
      } catch { throw new Error("This is not a valid review JSON file. Export a review from this page to see the supported format."); }
      if (!keysExactly(value, ["schemaVersion", "kind", "catalogueCount", "exportedAt", "decisions"])
        || value.schemaVersion !== 1 || value.kind !== KIND || value.catalogueCount !== tools.length
        || typeof value.exportedAt !== "string" || value.exportedAt.length > 40
        || !Number.isFinite(Date.parse(value.exportedAt)) || !Array.isArray(value.decisions)
        || value.decisions.length !== tools.length)
        throw new Error("The file must contain a version 1 review for all 548 tools.");
      const imported = new Map();
      for (const row of value.decisions) {
        if (!keysExactly(row, ["id", "name", "category", "state"]) || typeof row.id !== "string"
          || !byId.has(row.id) || imported.has(row.id) || !STATES.has(row.state))
          throw new Error("The file contains an unknown, duplicate, missing or invalid tool decision. Nothing was imported.");
        const tool = byId.get(row.id);
        if (row.name !== tool.name || row.category !== tool.category)
          throw new Error("Tool names or categories do not match this catalogue. Nothing was imported.");
        imported.set(row.id, row.state);
      }
      return imported;
    }
    function storageStatus(message, error = false) {
      ui["storage-status"].textContent = message;
      ui["storage-status"].dataset.state = error ? "error" : "saved";
    }
    function persist() {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(snapshot()));
        storageAvailable = true;
        storageStatus("Choices saved in this browser. They do not change the app.");
      } catch {
        storageAvailable = false;
        storageStatus("Browser storage is unavailable. Export JSON to keep the choices in this tab.", true);
      }
    }
    try {
      const saved = localStorage.getItem(STORAGE_KEY);
      if (saved !== null) {
        decisions = parseImport(saved);
        storageStatus("Saved choices restored from this browser.");
      } else storageStatus("Choices stay in this browser. Export JSON for a backup.");
    } catch {
      storageAvailable = false;
      storageStatus("Saved choices could not be loaded. No stored data was changed; export your new choices as JSON.", true);
      announce("Browser storage could not be read. You can still review tools and export your decisions.");
    }

    function matchedTools() {
      const words = normalize(ui.search.value.trim().slice(0, 200)).split(/\s+/).filter(Boolean);
      const filter = (STATES.has(ui["status-filter"].value) || ui["status-filter"].value === "active") ? ui["status-filter"].value : "all";
      return tools.filter(tool => (!category || tool.category === category)
        && (filter === "all" || (filter === "active" ? decisions.get(tool.id) !== "reject" : decisions.get(tool.id) === filter))
        && words.every(word => searchable.get(tool.id).includes(word)))
        .sort((a, b) => (ui.sort.value === "category" ? collator.compare(a.category, b.category) : 0)
          || collator.compare(a.name, b.name) || collator.compare(a.id, b.id));
    }
    function focusSnapshot() {
      const active = document.activeElement;
      if (!(active instanceof HTMLElement)) return null;
      const card = active.closest(".tool-card");
      if (card && ui.tools.contains(card)) return { kind: "card", id: card.dataset.id,
        action: active.dataset.action, index: visible.findIndex(tool => tool.id === card.dataset.id) };
      if (ui.categories.contains(active) && active.dataset.category !== undefined)
        return { kind: "category", category: active.dataset.category };
      return null;
    }
    function focusResult() {
      ui["result-count"].tabIndex = -1;
      ui["result-count"].focus({ preventScroll: true });
    }
    function restoreFocus(previous, cards, navButtons) {
      if (!previous) {
        if (document.activeElement instanceof HTMLButtonElement && document.activeElement.disabled) focusResult();
        return;
      }
      if (previous.kind === "category") {
        navButtons.get(previous.category)?.focus({ preventScroll: true });
        return;
      }
      let card = cards.get(previous.id);
      if (!card && visible.length) card = cards.get(visible[Math.min(Math.max(previous.index, 0), visible.length - 1)].id);
      if (!card) { focusResult(); return; }
      const action = ["keep", "reject", "reset"].includes(previous.action) ? previous.action : "keep";
      card.querySelector(`button[data-action="${action}"]`)?.focus({ preventScroll: true });
    }
    function render(previous = focusSnapshot()) {
      visible = matchedTools();
      const totals = { pending: 0, keep: 0, reject: 0 };
      for (const state of decisions.values()) totals[state]++;
      const reviewed = totals.keep + totals.reject;
      ui["section-title"].textContent = category || (ui["status-filter"].value === "active" ? "Not rejected" : "All tools");
      ui["result-count"].textContent = `${visible.length} of ${tools.length} tools`;
      ui.progress.max = tools.length;
      ui.progress.value = reviewed;
      ui.progress.setAttribute("aria-label", "Tool review progress");
      ui["progress-label"].textContent = `${reviewed} of ${tools.length} reviewed · ${Math.round(reviewed / tools.length * 100)}%`;
      ui.summary.replaceChildren(...[["keep", "Keep"], ["reject", "Reject"], ["pending", "To review"]].map(([state, label]) => {
        const item = element("span", "summary-item");
        item.dataset.state = state;
        item.append(element("strong", "", String(totals[state])), document.createTextNode(` ${label}`));
        return item;
      }));
      ui.undo.disabled = undoBatch === null;
      ui.undo.setAttribute("aria-label", undoBatch ? `Undo last change to ${undoBatch.length} ${undoBatch.length === 1 ? "tool" : "tools"}` : "No change to undo");
      ui["clear-filters"].disabled = !category && !ui.search.value && ui["status-filter"].value === "active";
      for (const [state, id] of [["keep", "keep-visible"], ["reject", "reject-visible"]]) {
        const count = visible.filter(tool => decisions.get(tool.id) !== state).length;
        ui[id].disabled = count === 0;
        ui[id].textContent = `${state === "keep" ? "Keep" : "Reject"} visible (${count})`;
      }

      const nav = document.createDocumentFragment();
      const navButtons = new Map();
      for (const name of [null, ...categories]) {
        const rows = name === null ? tools : tools.filter(tool => tool.category === name);
        const pending = rows.filter(tool => decisions.get(tool.id) === "pending").length;
        const button = element("button", "category-button");
        button.type = "button";
        button.dataset.category = name || "";
        button.setAttribute("aria-label", `${name || "All tools"}, ${rows.length} tools, ${pending} to review`);
        if (category === name) button.setAttribute("aria-current", "true");
        button.append(element("span", "category-label", name || "All tools"), element("span", "category-count", String(rows.length)));
        nav.append(button);
        navButtons.set(name || "", button);
      }
      ui.categories.replaceChildren(nav);
      const fragment = document.createDocumentFragment();
      const cards = new Map();
      for (const tool of visible) {
        const state = decisions.get(tool.id);
        const article = element("article", "tool-card");
        article.dataset.id = tool.id;
        article.dataset.state = state;
        const heading = element("h3", "", tool.name);
        heading.id = `tool-title-${tool.index}`;
        article.setAttribute("aria-labelledby", heading.id);
        const categoryLabel = element("span", "tool-category", tool.category);
        const status = element("span", "tool-status", state === "pending" ? "To review" : state === "keep" ? "Keep" : "Reject");
        status.setAttribute("aria-label", `Decision: ${state === "pending" ? "not reviewed" : state}`);
        const actions = element("div", "tool-actions");
        for (const [action, label] of [["keep", "Keep"], ["reject", "Reject"], ["reset", "Reset"]]) {
          const button = element("button", "tool-action", label);
          button.type = "button";
          button.dataset.action = action;
          button.setAttribute("aria-label", `${label} ${tool.name}${action === "reset" ? " to pending" : ""}`);
          button.setAttribute("aria-pressed", String(action === "reset" ? state === "pending" : state === action));
          actions.append(button);
        }
        const cardMeta = element("div", "tool-meta");
        cardMeta.append(categoryLabel, status);
        article.append(cardMeta, heading, element("p", "description", tool.description), actions);
        cards.set(tool.id, article);
        fragment.append(article);
      }
      if (!visible.length) {
        const empty = element("div", "empty-state");
        empty.append(element("h3", "", "No matching tools"), element("p", "", "Try another search, category or review status."));
        const clear = element("button", "", "Clear filters");
        clear.type = "button";
        clear.dataset.clearFilters = "true";
        empty.append(clear);
        fragment.append(empty);
      }
      ui.tools.replaceChildren(fragment);
      restoreFocus(previous, cards, navButtons);
    }
    function applyChanges(entries, message, previous = focusSnapshot()) {
      const changes = entries.filter(([id, state]) => byId.has(id) && STATES.has(state) && decisions.get(id) !== state)
        .map(([id, next]) => ({ id, previous: decisions.get(id), next }));
      if (!changes.length) { announce("No decisions changed."); return; }
      for (const change of changes) decisions.set(change.id, change.next);
      undoBatch = changes;
      persist();
      render(previous);
      announce(`${message} ${changes.length} ${changes.length === 1 ? "tool" : "tools"} changed. Undo is available.${storageAvailable ? "" : " Export JSON to retain these choices."}`);
    }
    function clearFilters() {
      category = null;
      ui.search.value = "";
      ui["status-filter"].value = "active";
      render(null);
      ui.search.focus();
      announce(`${visible.length} tools shown. Rejected tools are hidden.`);
    }
    function filterSignature() {
      return JSON.stringify([category, ui.search.value, ui["status-filter"].value, ui.sort.value,
        visible.map(tool => tool.id)]);
    }
    function confirmVisible(state) {
      if (ui["confirm-dialog"].open) return;
      const ids = visible.filter(tool => decisions.get(tool.id) !== state).map(tool => tool.id);
      if (!ids.length) return;
      confirmation = { type: "visible", state, ids, signature: filterSignature(), origin: document.activeElement };
      const verb = state === "keep" ? "Keep" : "Reject";
      ui["confirm-title"].textContent = `${verb} ${ids.length} visible ${ids.length === 1 ? "tool" : "tools"}?`;
      ui["confirm-description"].textContent = `Only the ${ids.length} matching ${ids.length === 1 ? "tool whose decision differs" : "tools whose decisions differ"} will change. Hidden tools stay unchanged. You can undo this whole batch. These decisions do not modify Polymath.`;
      ui["confirm-apply"].textContent = `${verb} ${ids.length} ${ids.length === 1 ? "tool" : "tools"}`;
      ui["confirm-dialog"].showModal();
      ui["confirm-cancel"].focus();
    }
    function closeConfirmation() {
      const batch = confirmation;
      confirmation = null;
      ui["confirm-dialog"].close();
      if (batch?.origin instanceof HTMLElement && batch.origin.isConnected
        && !batch.origin.disabled) batch.origin.focus({ preventScroll: true });
      else focusResult();
      return batch;
    }
    function confirmImport(imported) {
      if (ui["confirm-dialog"].open) { announce("Finish the open confirmation before importing a review."); return; }
      const entries = [...imported].filter(([id, state]) => decisions.get(id) !== state);
      if (!entries.length) { announce("The imported review matches your current choices. Nothing changed."); return; }
      confirmation = { type: "import", entries, baseline: JSON.stringify([...decisions]), origin: document.activeElement };
      ui["confirm-title"].textContent = `Import ${entries.length} changed ${entries.length === 1 ? "decision" : "decisions"}?`;
      ui["confirm-description"].textContent = `The file contains all ${tools.length} tools. Import replaces ${entries.length} of your current decisions, including hidden tools. You can undo the whole import. This does not modify Polymath.`;
      ui["confirm-apply"].textContent = "Import choices";
      ui["confirm-dialog"].showModal();
      ui["confirm-cancel"].focus();
    }
    function download(text, mime, extension) {
      const blob = new Blob([text], { type: mime });
      const url = URL.createObjectURL(blob);
      const link = element("a");
      link.href = url;
      link.download = `polymath-tool-review-${new Date().toISOString().slice(0, 10)}.${extension}`;
      link.hidden = true;
      document.body.append(link);
      link.click();
      link.remove();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      announce(`Exported all ${tools.length} tool decisions as ${extension.toUpperCase()}.`);
    }
    function csvCell(value) {
      let text = String(value);
      if (/^\s*[=+\-@]/u.test(text) || /^[\t\r\n]/.test(text)) text = `'${text}`;
      return `"${text.replaceAll('"', '""')}"`;
    }

    ui.tools.addEventListener("click", event => {
      const button = event.target.closest("button");
      if (!button || !ui.tools.contains(button)) return;
      if (button.dataset.clearFilters) { clearFilters(); return; }
      const card = button.closest(".tool-card");
      const state = button.dataset.action === "reset" ? "pending" : button.dataset.action;
      if (!card || !STATES.has(state)) return;
      applyChanges([[card.dataset.id, state]], state === "pending" ? "Reset to pending." : state === "keep" ? "Marked Keep." : "Marked Reject.");
    });
    ui.categories.addEventListener("click", event => {
      const button = event.target.closest("button[data-category]");
      if (!button || !ui.categories.contains(button)) return;
      category = button.dataset.category || null;
      render({ kind: "category", category: category || "" });
      announce(`${visible.length} matching tools in ${category || "all categories"}.`);
    });
    for (const [node, event] of [[ui.search, "input"], [ui["status-filter"], "change"], [ui.sort, "change"]]) {
      node.addEventListener(event, () => { render(); announce(`${visible.length} matching tools.`); });
    }
    ui["clear-filters"].addEventListener("click", clearFilters);
    ui.undo.addEventListener("click", () => {
      if (!undoBatch) return;
      const batch = undoBatch;
      undoBatch = null;
      for (const change of batch) decisions.set(change.id, change.previous);
      persist();
      render();
      announce(`Undid the last change to ${batch.length} ${batch.length === 1 ? "tool" : "tools"}.`);
    });
    ui["keep-visible"].addEventListener("click", () => confirmVisible("keep"));
    ui["reject-visible"].addEventListener("click", () => confirmVisible("reject"));
    ui["confirm-cancel"].addEventListener("click", event => { event.preventDefault(); closeConfirmation(); });
    ui["confirm-dialog"].addEventListener("cancel", event => { event.preventDefault(); closeConfirmation(); });
    ui["confirm-apply"].addEventListener("click", event => {
      event.preventDefault();
      const batch = closeConfirmation();
      if (!batch) return;
      if (batch.type === "import") {
        if (batch.baseline !== JSON.stringify([...decisions])) {
          announce("Your choices changed. Select the review file again to confirm the updated import.");
          return;
        }
        applyChanges(batch.entries, "Imported review.", null);
        return;
      }
      if (batch.signature !== filterSignature()) {
        announce("The visible tools changed. Choose the bulk action again to review its updated count.");
        return;
      }
      applyChanges(batch.ids.map(id => [id, batch.state]), batch.state === "keep" ? "Marked visible tools Keep." : "Marked visible tools Reject.");
    });
    ui["export-json"].addEventListener("click", () => download(`${JSON.stringify(snapshot(), null, 2)}\n`, "application/json;charset=utf-8", "json"));
    ui["export-csv"].addEventListener("click", () => {
      const rows = [["id", "name", "category", "decision"], ...snapshot().decisions.map(row => [row.id, row.name, row.category, row.state])];
      download(`\uFEFF${rows.map(row => row.map(csvCell).join(",")).join("\r\n")}\r\n`, "text/csv;charset=utf-8", "csv");
    });
    ui["import-file"].addEventListener("change", async () => {
      const file = ui["import-file"].files?.[0];
      ui["import-file"].value = "";
      if (!file) return;
      const generation = ++importGeneration;
      try {
        if (file.size > MAX_IMPORT_BYTES) throw new Error("The review file must be no larger than 1 MiB.");
        const imported = parseImport(await file.text());
        if (generation !== importGeneration) return;
        confirmImport(imported);
      } catch (error) {
        if (generation === importGeneration) announce(`Import failed. ${error instanceof Error ? error.message : "The file could not be read."} Existing choices are unchanged.`);
      }
    });
    window.addEventListener("storage", event => {
      if (event.key !== STORAGE_KEY) return;
      try {
        decisions = event.newValue === null ? new Map(tools.map(tool => [tool.id, "pending"])) : parseImport(event.newValue);
        undoBatch = null;
        confirmation = null;
        if (ui["confirm-dialog"].open) ui["confirm-dialog"].close();
        render();
        storageStatus("Review updated from another tab.");
        announce("Choices changed in another tab. This view is now up to date.");
      } catch {
        storageStatus("Another tab supplied an unreadable review. Your current choices were kept.", true);
        announce("Another tab supplied an unreadable review. Your current choices were kept.");
      }
    });
    document.addEventListener("keydown", event => {
      const target = event.target;
      if (event.key !== "/" || event.ctrlKey || event.metaKey || event.altKey
        || ui["confirm-dialog"].open || (target instanceof HTMLElement
          && (target.isContentEditable || target.closest("input, textarea, select")))) return;
      event.preventDefault();
      ui.search.focus();
    });
    const themeToggle = document.getElementById("theme-toggle");
    if (themeToggle) {
      let theme = document.documentElement.dataset.theme || "light";
      try { const stored = localStorage.getItem(THEME_KEY); if (["light", "dark"].includes(stored)) theme = stored; } catch { /* Decision storage has its own visible status. */ }
      function paintTheme() {
        document.documentElement.dataset.theme = theme;
        themeToggle.setAttribute("aria-label", `Switch to ${theme === "dark" ? "light" : "dark"} theme`);
        themeToggle.setAttribute("aria-pressed", String(theme === "dark"));
        themeToggle.textContent = theme === "dark" ? "Light mode" : "Dark mode";
      }
      paintTheme();
      themeToggle.addEventListener("click", () => {
        theme = theme === "dark" ? "light" : "dark";
        paintTheme();
        try { localStorage.setItem(THEME_KEY, theme); } catch { announce("Theme changed for this tab; browser storage is unavailable."); }
      });
    }
    render(null);
    window.ToolReview = Object.freeze({ schemaVersion: 1,
      getSnapshot: () => snapshot(), getVisibleIds: () => visible.map(tool => tool.id),
      validateImport: text => [...parseImport(text)].map(([id, state]) => ({ id, state })) });
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start, { once: true });
  else start();
})();
