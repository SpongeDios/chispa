import { strict as assert } from "node:assert";
import { test } from "node:test";
import type { ChatLine } from "./desktop-types";
import { mentions, namesMe } from "./mentions";

const line = (login: string, parts: ChatLine["parts"]): ChatLine => ({ id: "1", login, displayName: login, color: "", badges: [], parts, action: false });

test("a name in the text counts as a whole word, with or without @", () => {
  assert.equal(mentions("@Chispa_Fan hola", "chispa_fan"), true);
  assert.equal(mentions("hola chispa_fan!", "chispa_fan"), true);
  assert.equal(mentions("hola chispa_fanatico", "chispa_fan"), false);
  assert.equal(mentions("hola", ""), false);
});

test("a login with regex characters is taken literally", () => {
  assert.equal(mentions("hola a.b", "a.b"), true);
  assert.equal(mentions("hola axb", "a.b"), false);
});

test("a Twitch mention of the person names them", () => {
  assert.equal(namesMe(line("otro", [{ kind: "mention", text: "@Yo", login: "yo" }]), "yo"), true);
  assert.equal(namesMe(line("otro", [{ kind: "mention", text: "@alguien", login: "alguien" }]), "yo"), false);
});

test("an emote that happens to spell the name is not a mention", () => {
  assert.equal(namesMe(line("otro", [{ kind: "emote", text: "yo", url: "https://static-cdn.jtvnw.net/x" }]), "yo"), false);
});

test("the person's own lines are not mentions", () => {
  assert.equal(namesMe(line("Yo", [{ kind: "text", text: "soy yo" }]), "yo"), false);
});
