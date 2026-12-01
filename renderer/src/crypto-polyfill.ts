// `crypto.randomUUID` is only exposed in a secure context. The desktop WebView
// serves the app from a non-secure origin (e.g. `http://dioxus.index.html` on
// Windows WebView2), where `crypto.randomUUID` is therefore undefined. macOS
// WKWebView happens to expose it, which is why this only bites on Windows/Linux.
// Mermaid calls `crypto.randomUUID()` during rendering, so without this polyfill
// every diagram fails with "TypeError: crypto.randomUUID is not a function".
//
// `crypto.getRandomValues` IS available in non-secure contexts, so we build a
// spec-compliant v4 UUID from it. Imported first in main.ts so it runs before
// Mermaid (or anything else) is evaluated.
if (typeof crypto !== "undefined" && typeof crypto.randomUUID !== "function") {
  const hex: string[] = [];
  for (let i = 0; i < 256; i++) {
    hex.push((i + 0x100).toString(16).slice(1));
  }

  const randomUUID = (): string => {
    const b = new Uint8Array(16);
    crypto.getRandomValues(b);
    b[6] = (b[6] & 0x0f) | 0x40; // version 4
    b[8] = (b[8] & 0x3f) | 0x80; // variant 10xx
    return (
      hex[b[0]] + hex[b[1]] + hex[b[2]] + hex[b[3]] +
      "-" + hex[b[4]] + hex[b[5]] +
      "-" + hex[b[6]] + hex[b[7]] +
      "-" + hex[b[8]] + hex[b[9]] +
      "-" + hex[b[10]] + hex[b[11]] + hex[b[12]] + hex[b[13]] + hex[b[14]] + hex[b[15]]
    );
  };

  (crypto as Crypto).randomUUID = randomUUID as Crypto["randomUUID"];
}
