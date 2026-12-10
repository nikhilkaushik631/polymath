// Polymath's local presentation controller. Imported scripts never execute.
(() => {
  "use strict";
  const send = (kind, extra = {}) => {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify({kind, ...extra}));
    }
  };
  try {
    const root = document.getElementById("polymath-viewer-root");
    const styles = document.getElementById("polymath-slide-styles");
    if (!root || !styles) throw new Error("Missing viewer shell");
    const hosts = Array.from(root.querySelectorAll(".polymath-slide-content"));
    const pages = hosts.map(host => host.querySelector("template.polymath-page-content"));
    if (!hosts.length || pages.some(page => !page)) throw new Error("Missing document pages");
    const documentMode = root.dataset.document === "true";
    const dimension = (value, fallback) => {
      const number = Number(value);
      return Number.isFinite(number) && number >= 1 && number <= 100000 ? number : fallback;
    };
    const width = dimension(root.dataset.width, 1920);
    const height = dimension(root.dataset.height, 1080);
    const shadows = new WeakMap();
    let activeShadow = null;
    let activeIndex = 0;
    let deck = null;
    const pause = () => {
      if (activeShadow) activeShadow.querySelectorAll("video,audio").forEach(media => media.pause());
    };
    const current = () => deck ? deck.getIndices().h : 0;
    const report = kind => send(kind, {index: current(), total: hosts.length});
    const go = index => {
      if (Number.isInteger(index) && index >= 0 && index < hosts.length && deck) deck.slide(index);
    };
    const key = event => {
      if (event.key === "Escape") {
        event.preventDefault(); event.stopPropagation(); send("escape"); return;
      }
      if (documentMode || event.altKey || event.ctrlKey || event.metaKey) return;
      const target = event.target;
      if (target instanceof Element && target.closest("input,textarea,select,button,video,audio,[contenteditable='true']")) return;
      if (["ArrowRight", "ArrowDown", "PageDown", " "].includes(event.key)) {
        event.preventDefault(); event.stopPropagation(); deck.next();
      } else if (["ArrowLeft", "ArrowUp", "PageUp"].includes(event.key)) {
        event.preventDefault(); event.stopPropagation(); deck.prev();
      } else if (event.key === "Home") {
        event.preventDefault(); event.stopPropagation(); go(0);
      } else if (event.key === "End") {
        event.preventDefault(); event.stopPropagation(); go(hosts.length - 1);
      }
    };
    const mount = index => {
      if (activeShadow && activeIndex === index) return;
      pause();
      if (activeShadow) activeShadow.replaceChildren();
      const host = hosts[index];
      host.tabIndex = 0;
      let shadow = shadows.get(host);
      if (!shadow) {
        shadow = host.attachShadow({mode: "closed"});
        shadows.set(host, shadow);
        shadow.addEventListener("keydown", key, true);
        shadow.addEventListener("click", event => {
          const anchor = event.target instanceof Element ? event.target.closest("a") : null;
          if (!anchor) return;
          event.preventDefault();
          const href = anchor.getAttribute("href") || "";
          if (documentMode && href.startsWith("#")) {
            try {
              const target = shadow.getElementById(decodeURIComponent(href.slice(1)));
              if (target) target.scrollIntoView({block: "start"});
            } catch (_) { /* Malformed fragment links remain inert. */ }
          }
        }, true);
      }
      const base = document.createElement("style");
      base.textContent = documentMode
        ? ":host{display:block;width:100%;height:100%;overflow:auto}html{display:block;min-height:100%;box-sizing:border-box}body{display:block;margin:8px;box-sizing:border-box}"
        : ":host{display:block;width:100%;height:100%;overflow:hidden}html,body{display:block;margin:0;width:100%;height:100%;box-sizing:border-box;overflow:hidden}";
      shadow.append(base, styles.content.cloneNode(true));
      const html = document.createElement("html");
      const body = document.createElement("body");
      body.append(pages[index].content.cloneNode(true));
      html.append(body);
      shadow.append(html);
      if (!documentMode) {
        for (const element of body.children) {
          if (element.localName === "svg") {
            element.style.width = "100%";
            element.style.height = "100%";
            element.style.display = "block";
          }
        }
      }
      activeIndex = index;
      activeShadow = shadow;
    };
    Object.defineProperty(window, "polymathPresentation", {
      value: Object.freeze({go, next: () => go(current() + 1), previous: () => go(current() - 1), pause,
        focus: () => hosts[current()].focus({preventScroll: true})}),
      writable: false, configurable: false
    });
    document.addEventListener("keydown", event => {
      // Closed shadows retarget to their host. Their own listener sees the actual
      // form/media target, so the outer listener must not process those keys twice.
      const host = event.target instanceof Element ? event.target.closest(".polymath-slide-content") : null;
      if (host && shadows.get(host)?.activeElement) return;
      key(event);
    }, true);
    document.addEventListener("visibilitychange", () => { if (document.hidden) pause(); });
    if (documentMode) {
      root.classList.remove("reveal");
      root.style.cssText = "width:100%;height:100%;overflow:hidden";
      const slideContainer = root.querySelector(".slides");
      slideContainer.style.cssText = "position:static;width:100%;height:100%;transform:none;overflow:hidden";
      const section = hosts[0].parentElement;
      section.style.cssText = "display:block;position:static;width:100%;height:100%;padding:0;margin:0";
      hosts[0].style.cssText = "width:100%;height:100%;overflow:auto;background:white";
      mount(0);
      report("ready");
    } else {
      hosts.forEach(host => { host.style.width = `${width}px`; host.style.height = `${height}px`; });
      deck = new Reveal(root, {
        width, height, margin: 0.025, minScale: 0.02, maxScale: 4,
        controls: false, progress: false, center: false, hash: false,
        history: false, keyboard: false, touch: true, overview: false,
        transition: "none", backgroundTransition: "none", autoSlide: 0,
        autoPlayMedia: false, embedded: true, postMessage: false,
        postMessageEvents: false, pause: false, plugins: []
      });
      deck.on("slidechanged", () => { mount(current()); report("slide"); });
      deck.initialize().then(() => { mount(current()); report("ready"); }).catch(() => send("error"));
    }
  } catch (_) {
    send("error");
  }
})();
