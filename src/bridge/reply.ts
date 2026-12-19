/**
 * The message the person is answering. Mentions sets it when a mention is tapped, and Chat sends the next message as
 * an answer to it. It lives in bridge because features never import each other.
 */

export type ReplyTarget = { id: string; name: string };

let target: ReplyTarget | null = null;
const listeners = new Set<(target: ReplyTarget | null) => void>();

export const reply = {
  get: (): ReplyTarget | null => target,
  set(next: ReplyTarget | null): void {
    target = next;
    for (const listener of listeners) listener(target);
  },
  /** Hears each change. Returns the way to stop hearing. */
  on(listener: (target: ReplyTarget | null) => void): () => void {
    listeners.add(listener);
    return () => void listeners.delete(listener);
  },
};
