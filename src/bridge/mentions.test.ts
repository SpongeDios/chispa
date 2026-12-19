import { strict as assert } from "node:assert";
import { test } from "node:test";
import type { ChatMessage } from "./desktop-types";
import { mentions, mentionsOf } from "./mentions";

test("a mention is the name as a whole word, with or without @", () => {
  assert.equal(mentions("@Chispa_Fan hola", "chispa_fan"), true);
  assert.equal(mentions("hola chispa_fan!", "chispa_fan"), true);
  assert.equal(mentions("hola chispa_fanatico", "chispa_fan"), false);
  assert.equal(mentions("hola", ""), false);
});

test("a login with regex characters is taken literally", () => {
  assert.equal(mentions("hola a.b", "a.b"), true);
  assert.equal(mentions("hola axb", "a.b"), false);
});

test("the person's own messages are not mentions", () => {
  const line = (login: string, text: string): ChatMessage => ({ id: login + text, login, displayName: login, color: "", text });
  const found = mentionsOf([line("yo", "soy yo"), line("otro", "@yo mira"), line("otro", "nada")], "yo");
  assert.deepEqual(found.map(message => message.text), ["@yo mira"]);
});
