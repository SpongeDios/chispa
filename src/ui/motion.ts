// The motion of the whole interface: one easing, one set of durations, and one reduced-motion query. The same values
// are the `--motion-*` properties in base.css. Every animation in TypeScript takes its timing from here.

export const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
export const easing = "cubic-bezier(.22, .7, .36, 1)";
/** Milliseconds. `enter` brings a new line in, `fade` swaps content. */
export const durations = { enter: 220, fade: 160 } as const;

/** A node that is not shown cannot animate. */
function still(node: HTMLElement): boolean {
  return reducedMotion.matches || !node.animate || !node.isConnected;
}

/** Slides a new piece up into place, as a message arrives. */
export function enter(node: HTMLElement): void {
  if (still(node)) return;
  node.animate(
    [{ opacity: 0, transform: "translateY(8px) scale(.985)" }, { opacity: 1, transform: "none" }],
    { duration: durations.enter, easing },
  );
}

/** Fades a piece in after it replaced another. */
export function fadeIn(node: HTMLElement): void {
  if (still(node)) return;
  node.animate([{ opacity: 0 }, { opacity: 1 }], { duration: durations.fade, easing });
}
