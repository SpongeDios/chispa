/**
 * Every word the person reads, in Spanish and English, side by side. Error codes from Rust (`platform::Code`) are
 * keys here too, so a refusal always reads as a sentence.
 */

const es = {
  appName: "Chispa",
  loginTitle: "Tu chat, sin ruido",
  loginNote: "Inicia sesión con Twitch para leer el chat, escribir y responder a quien te nombra.",
  logIn: "Iniciar sesión con Twitch",
  loginCodeTitle: "Escribe este código en Twitch",
  loginCodeOpened: "Abrimos twitch.tv/activate en tu navegador. Escribe el código ahí y acepta los permisos.",
  loginCodeNotOpened: "Abre twitch.tv/activate en tu navegador, escribe el código y acepta los permisos.",
  loginWaiting: "Esperando a Twitch…",
  reopenLoginPage: "Abrir la página otra vez",
  cancel: "Cancelar",
  tryAgain: "Reintentar",
  logOut: "Cerrar sesión",
  loggedInAs: "Conectado como {login}",
  channelPrompt: "¿Qué chat quieres leer?",
  channelNote: "Escribe el nombre del canal de Twitch.",
  channelPlaceholder: "nombre del canal",
  join: "Entrar",
  changeChannel: "Cambiar",
  statusConnecting: "Conectando…",
  statusLive: "En vivo",
  statusReconnecting: "Reconectando…",
  chatEmptyTitle: "Todavía no hay mensajes",
  chatEmptyNote: "Cuando alguien escriba en el chat, aparecerá aquí.",
  writePlaceholder: "Escribe un mensaje…",
  replyingTo: "Respondiendo a {name}",
  answer: "Responder",
  windowMinimize: "Minimizar",
  windowMaximize: "Maximizar",
  windowClose: "Cerrar",
  mentionsHint: "Toca una mención para responderla.",
  send: "Enviar",
  mentionsTitle: "Menciones",
  tabChat: "Chat",
  tabMentions: "Menciones",
  tabAccount: "Cuenta",
  accountUser: "Usuario",
  accountNote: "Chispa guarda tu sesión en el Administrador de credenciales de Windows.",
  accountVersion: "Chispa {version}",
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
  twitchUnavailable: "No se pudo conectar con Twitch. Revisa tu internet.",
  twitchRefused: "Twitch rechazó el pedido.",
  loginExpired: "El código venció. Pide uno nuevo.",
  loginDenied: "No aceptaste los permisos en Twitch.",
  sessionExpired: "Tu sesión venció. Inicia sesión de nuevo.",
  notLoggedIn: "Primero inicia sesión.",
  channelNotFound: "No existe un canal con ese nombre.",
  chatNotAllowed: "Twitch no te deja leer ese chat.",
  chatBanned: "Te banearon en ese chat.",
  twitchLimit: "Twitch pidió esperar un momento. Inténtalo en un rato.",
  notInChannel: "Primero entra a un chat.",
  messageTooLong: "El mensaje tiene más de 500 caracteres.",
  sendNotAllowed: "Twitch no te deja escribir en este chat.",
  messageDuplicate: "Twitch no deja repetir el mismo mensaje tan seguido.",
  slowMode: "El chat está en modo lento. Espera un poco.",
  followersOnly: "Este chat es solo para seguidores.",
  subsOnly: "Este chat es solo para suscriptores.",
  emoteOnly: "Este chat solo acepta emotes.",
  timedOut: "No puedes escribir ahora: tienes un timeout o un aviso pendiente en Twitch.",
  messageHeld: "AutoMod retuvo tu mensaje para que lo revise un moderador.",
  messageNotSent: "Twitch no envió el mensaje.",
};

export type Message = keyof typeof es;

const en: Record<Message, string> = {
  appName: "Chispa",
  loginTitle: "Your chat, without the noise",
  loginNote: "Log in with Twitch to read the chat, write, and answer whoever names you.",
  logIn: "Log in with Twitch",
  loginCodeTitle: "Enter this code on Twitch",
  loginCodeOpened: "We opened twitch.tv/activate in your browser. Enter the code there and accept the permissions.",
  loginCodeNotOpened: "Open twitch.tv/activate in your browser, enter the code and accept the permissions.",
  loginWaiting: "Waiting for Twitch…",
  reopenLoginPage: "Open the page again",
  cancel: "Cancel",
  tryAgain: "Try again",
  logOut: "Log out",
  loggedInAs: "Connected as {login}",
  channelPrompt: "Which chat do you want to read?",
  channelNote: "Type the name of the Twitch channel.",
  channelPlaceholder: "channel name",
  join: "Join",
  changeChannel: "Change",
  statusConnecting: "Connecting…",
  statusLive: "Live",
  statusReconnecting: "Reconnecting…",
  chatEmptyTitle: "No messages yet",
  chatEmptyNote: "When someone writes in the chat, it shows up here.",
  writePlaceholder: "Write a message…",
  replyingTo: "Replying to {name}",
  answer: "Reply",
  windowMinimize: "Minimize",
  windowMaximize: "Maximize",
  windowClose: "Close",
  mentionsHint: "Tap a mention to answer it.",
  send: "Send",
  mentionsTitle: "Mentions",
  tabChat: "Chat",
  tabMentions: "Mentions",
  tabAccount: "Account",
  accountUser: "User",
  accountNote: "Chispa keeps your session in the Windows Credential Manager.",
  accountVersion: "Chispa {version}",
  mentionsEmpty: "Nobody has named you yet.",
  unsupported: "This does not work on this system.",
  badRequest: "The app did not understand the request.",
  notPermitted: "This window cannot do that.",
  secretsUnavailable: "Windows did not let Chispa read your saved session.",
  saveFailed: "Could not save.",
  workerUnavailable: "Something failed inside the app. Try again.",
  notAWebPage: "That address is not a secure web page.",
  browserUnavailable: "Could not open the browser.",
  twitchUnavailable: "Could not reach Twitch. Check your internet.",
  twitchRefused: "Twitch refused the request.",
  loginExpired: "The code expired. Ask for a new one.",
  loginDenied: "You did not accept the permissions on Twitch.",
  sessionExpired: "Your session expired. Log in again.",
  notLoggedIn: "Log in first.",
  channelNotFound: "There is no channel with that name.",
  chatNotAllowed: "Twitch does not let you read that chat.",
  chatBanned: "You were banned from that chat.",
  twitchLimit: "Twitch asked to wait a moment. Try again shortly.",
  notInChannel: "Join a chat first.",
  messageTooLong: "The message is longer than 500 characters.",
  sendNotAllowed: "Twitch does not let you write in this chat.",
  messageDuplicate: "Twitch does not allow the same message again so soon.",
  slowMode: "The chat is in slow mode. Wait a little.",
  followersOnly: "This chat is for followers only.",
  subsOnly: "This chat is for subscribers only.",
  emoteOnly: "This chat only takes emotes.",
  timedOut: "You cannot write now: you have a timeout or a warning to acknowledge on Twitch.",
  messageHeld: "AutoMod held your message for a moderator to review.",
  messageNotSent: "Twitch did not send the message.",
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

/** The sentence for a refusal from the app, whatever shape it came in. */
export function refusal(code: unknown): string {
  return isMessage(code) ? t(code) : t("workerUnavailable");
}
