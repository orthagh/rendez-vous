// Descriptions d'événements : Google renvoie du HTML (liens, gras, listes)
// écrit par n'importe quel organisateur. On ne garde qu'un sous-ensemble
// inoffensif : ni script, ni style, ni image (pixels de suivi).

import DOMPurify from "dompurify";

const ALLOWED_TAGS = ["a", "b", "strong", "i", "em", "u", "br", "p", "div", "span", "ul", "ol", "li", "code", "pre"];

/** HTML assaini, ou `null` si la description est du texte brut. */
export function descriptionHtml(description: string): string | null {
  if (!/<[a-z][\s\S]*>/i.test(description)) return null;
  return DOMPurify.sanitize(description, {
    ALLOWED_TAGS,
    ALLOWED_ATTR: ["href"],
    ALLOWED_URI_REGEXP: /^https?:/i,
  });
}
