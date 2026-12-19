/**
 * Every word the person reads, in Spanish and English, side by side. Error codes from Rust (`platform::Code`) are
 * keys here too, so a refusal always reads as a sentence.
 */

const es = {
  appName: "Chispa",
  loginTitle: "Tu chat, sin ruido",
  loginNote: "Inicia sesión con Twitch para leer el chat, escribir y responder a quien te nombra.",
  logIn: "Iniciar sesión con Twitch",
  logInSoon: "El inicio de sesión llega en la etapa 1.",
  logOut: "Cerrar sesión",
  loggedInAs: "Conectado como {login}",
  chatEmptyTitle: "Todavía no hay mensajes",
  chatEmptyNote: "Cuando alguien escriba en el chat, aparecerá aquí.",
  writePlaceholder: "Escribe un mensaje…",
  send: "Enviar",
  mentionsTitle: "Menciones",
  mentionsEmpty: "Nadie te ha nombrado todavía.",
  // Codes from Rust.
  unsupported: "Esto no funciona en este sistema.",
  badRequest: "La app no entendió el pedido.",
  notPermitted: "Esta ventana no puede hacer eso.",
  secretsUnavailable: "Windows no dejó leer tu sesión guardada.",
  saveFailed: "No se pudo guardar.",
  workerUnavailable: "Algo falló dentro de la app. Inténtalo de nuevo.",
  notAWebPage: "Esa dirección no es una página web segura.",
  browserUnavailable: "No se pudo abrir el navegador.",
};

export type Message = keyof typeof es;

const en: Record<Message, string> = {
  appName: "Chispa",
  loginTitle: "Your chat, without the noise",
  loginNote: "Log in with Twitch to read the chat, write, and answer whoever names you.",
  logIn: "Log in with Twitch",
  logInSoon: "Logging in arrives in stage 1.",
  logOut: "Log out",
  loggedInAs: "Connected as {login}",
  chatEmptyTitle: "No messages yet",
  chatEmptyNote: "When someone writes in the chat, it shows up here.",
  writePlaceholder: "Write a message…",
  send: "Send",
  mentionsTitle: "Mentions",
  mentionsEmpty: "Nobody has named you yet.",
  unsupported: "This does not work on this system.",
  badRequest: "The app did not understand the request.",
  notPermitted: "This window cannot do that.",
  secretsUnavailable: "Windows did not let Chispa read your saved session.",
  saveFailed: "Could not save.",
  workerUnavailable: "Something failed inside the app. Try again.",
  notAWebPage: "That address is not a secure web page.",
  browserUnavailable: "Could not open the browser.",
};

export type Language = "es" | "en";

export const messages: Record<Language, Record<Message, string>> = { es, en };

let language: Language = typeof navigator !== "undefined" && navigator.language.startsWith("en") ? "en" : "es";

export function setLanguage(next: Language): void {
  language = next;
}

/** The words of `key` in the current language, with `{name}` slots filled from `values`. */
export function t(key: Message, values: Record<string, string> = {}): string {
  return messages[language][key].replace(/\{(\w+)\}/g, (slot, name: string) => values[name] ?? slot);
}

/** True when `key` names a message, for codes that arrive from Rust as plain strings. */
export function isMessage(key: unknown): key is Message {
  return typeof key === "string" && key in es;
}
