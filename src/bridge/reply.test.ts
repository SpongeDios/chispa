import { strict as assert } from "node:assert";
import { test } from "node:test";
import { reply } from "./reply";

test("the answer target reaches whoever hears it, until they stop", () => {
  const heard: (string | null)[] = [];
  const stop = reply.on(target => heard.push(target?.name ?? null));
  reply.set({ id: "abc-1", name: "Luna" });
  assert.deepEqual(reply.get(), { id: "abc-1", name: "Luna" });
  reply.set(null);
  stop();
  reply.set({ id: "abc-2", name: "Sol" });
  assert.deepEqual(heard, ["Luna", null]);
  reply.set(null);
});
