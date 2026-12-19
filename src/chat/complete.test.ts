import { strict as assert } from "node:assert";
import { test } from "node:test";
import { completer, remember } from "./complete";

const words = { names: ["Luna_Dev", "lucas", "KappaKing"], emotes: ["LUL", "LULW", "Clap", "catJAM"] };

test("letters complete an emote first, then a name, and Tab goes on", () => {
  const complete = completer(() => words);
  const first = complete.next("jaja lu", 7)!;
  assert.deepEqual(first, { value: "jaja LUL ", caret: 9 });
  const second = complete.next(first.value, first.caret)!;
  assert.equal(second.value, "jaja LULW ");
  const third = complete.next(second.value, second.caret)!;
  assert.equal(third.value, "jaja Luna_Dev ");
  const back = complete.next(third.value, third.caret, true)!;
  assert.equal(back.value, "jaja LULW ");
});

test("an at sign completes only names and keeps the at sign", () => {
  const complete = completer(() => words);
  assert.deepEqual(complete.next("hola @lu", 8), { value: "hola @Luna_Dev ", caret: 15 });
});

test("the text after the caret stays", () => {
  const complete = completer(() => words);
  assert.deepEqual(complete.next("cla buenisimo", 3), { value: "Clap buenisimo", caret: 5 });
});

test("nothing to complete answers nothing", () => {
  const complete = completer(() => words);
  assert.equal(complete.next("hola ", 5), null);
  assert.equal(complete.next("zzz", 3), null);
  assert.equal(complete.next("@", 1), null);
});

test("recent names move to the front without repeats", () => {
  const names = ["a", "B"];
  remember(names, "b");
  remember(names, "c", 2);
  assert.deepEqual(names, ["c", "b"]);
});
