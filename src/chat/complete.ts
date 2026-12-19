/**
 * Tab completion of the word before the caret, as in other chat clients: `@` and a few letters complete a name;
 * letters alone complete an emote or a name. Tab again goes to the next option, Shift+Tab to the one before.
 */

export type Words = {
  /** Names of people who wrote in the chat, the most recent first. */
  names: readonly string[];
  /** Emote words of the channel. */
  emotes: readonly string[];
};

export type Completion = { value: string; caret: number };

/** How many options one Tab cycles through. */
const OPTIONS = 50;

type Cycle = { before: string; after: string; at: boolean; options: string[]; index: number; last: Completion };

export function completer(words: () => Words): { next: (value: string, caret: number, back?: boolean) => Completion | null } {
  let cycle: Cycle | null = null;

  const fill = (state: Cycle): Completion => {
    const word = `${state.at ? "@" : ""}${state.options[state.index]} `;
    const value = state.before + word + state.after;
    state.last = { value, caret: state.before.length + word.length };
    return state.last;
  };

  return {
    next(value, caret, back = false) {
      // The same text and caret as the last completion: the person pressed Tab again.
      if (cycle && cycle.last.value === value && cycle.last.caret === caret) {
        const count = cycle.options.length;
        cycle.index = (cycle.index + (back ? count - 1 : 1)) % count;
        return fill(cycle);
      }
      const start = value.lastIndexOf(" ", caret - 1) + 1;
      const typed = value.slice(start, caret);
      const at = typed.startsWith("@");
      const stem = (at ? typed.slice(1) : typed).toLowerCase();
      if (!stem) {
        cycle = null;
        return null;
      }
      const { names, emotes } = words();
      const sortedEmotes = emotes.filter(word => word.toLowerCase().startsWith(stem)).sort((a, b) => a.length - b.length || a.localeCompare(b));
      const matchingNames = names.filter(name => name.toLowerCase().startsWith(stem));
      const options = [...new Set(at ? matchingNames : [...sortedEmotes, ...matchingNames])].slice(0, OPTIONS);
      if (options.length === 0) {
        cycle = null;
        return null;
      }
      cycle = { before: value.slice(0, start), after: value.slice(caret).replace(/^ /, ""), at, options, index: back ? options.length - 1 : 0, last: { value, caret } };
      return fill(cycle);
    },
  };
}

/** Keeps a name at the front of a list of recent names, without repeats and up to `limit`. */
export function remember(names: string[], name: string, limit = 300): void {
  const index = names.findIndex(known => known.toLowerCase() === name.toLowerCase());
  if (index >= 0) names.splice(index, 1);
  names.unshift(name);
  if (names.length > limit) names.length = limit;
}
