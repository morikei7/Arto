// PlantUML rendering.
//
// Unlike Mermaid (a pure-JS library that renders in the browser), PlantUML is a
// Java tool with no in-browser renderer. We therefore render diagrams by asking
// a PlantUML server for an SVG. The server URL is provided by the Rust side via
// `globalThis.__ARTO_CONFIG__.plantumlServer` (configurable; default
// http://localhost:8080 — e.g. `docker run -d -p 8080:8080 plantuml/plantuml-server`).
//
// We point an <img> at `{server}/svg/~h{hex}`:
//   - `~h{hex}` is PlantUML's hexadecimal source encoding, so we need no deflate
//     library and no custom base64.
//   - Using <img> (instead of fetch + innerHTML) avoids CORS entirely: the
//     browser can load cross-origin images without the server sending CORS
//     headers, which the plantuml-server image does not.

const DEFAULT_SERVER = "http://localhost:8080";

function getServerUrl(): string {
  const cfg = (globalThis as { __ARTO_CONFIG__?: { plantumlServer?: string } }).__ARTO_CONFIG__;
  const url = cfg?.plantumlServer || DEFAULT_SERVER;
  return url.replace(/\/+$/, "");
}

/** Hex-encode UTF-8 text for PlantUML's `~h` URL format. */
function hexEncode(text: string): string {
  const bytes = new TextEncoder().encode(text);
  let out = "";
  for (const b of bytes) {
    out += b.toString(16).padStart(2, "0");
  }
  return out;
}

/** Wrap bare diagram bodies in @startuml/@enduml if no @start... directive is present. */
function normalizeSource(source: string): string {
  const trimmed = source.trim();
  if (/^@start/i.test(trimmed)) {
    return trimmed;
  }
  return `@startuml\n${trimmed}\n@enduml`;
}

export async function renderDiagrams(container: Element): Promise<void> {
  const blocks = container.querySelectorAll<HTMLElement>(
    "pre.preprocessed-plantuml:not([data-rendered])",
  );
  if (blocks.length === 0) {
    return;
  }

  const server = getServerUrl();

  blocks.forEach((element) => {
    const source = element.dataset.originalContent || element.textContent || "";
    if (!source.trim()) {
      element.dataset.rendered = "true";
      return;
    }

    const url = `${server}/svg/~h${hexEncode(normalizeSource(source))}`;

    const img = new Image();
    img.className = "plantuml-diagram";
    img.alt = "PlantUML diagram";
    img.decoding = "async";

    img.addEventListener("error", () => {
      element.innerHTML =
        `<div class="diagram-error">` +
        `<strong>PlantUML Error:</strong><br/>` +
        `Could not reach the PlantUML server at <code>${server}</code>, ` +
        `or the diagram source is invalid.<br/>` +
        `Start one with <code>docker run -d -p 8080:8080 plantuml/plantuml-server</code> ` +
        `or set <code>markdown.plantumlServer</code> in config.json.` +
        `</div>`;
      element.dataset.rendered = "true";
    });

    img.src = url;

    element.innerHTML = "";
    element.appendChild(img);
    element.dataset.rendered = "true";
  });
}
