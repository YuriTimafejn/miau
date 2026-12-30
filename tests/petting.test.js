import assert from "node:assert/strict";
import { test } from "node:test";

import { createPetting } from "../src/petting.js";

const OVER_HEAD = { overHead: true, buttons: 0 };

// Moves the pointer every 100 ms and returns the answer at each moment.
function stroke(petting, from, to, pointer = OVER_HEAD) {
  const answers = [];
  for (let now = from; now <= to; now += 100) answers.push(petting.move(now, pointer));
  return answers;
}

test("a pointer that only passes over the head is not a caress", () => {
  assert.ok(!stroke(createPetting(), 0, 500).includes(true));
});

test("stroking the head for long enough is a caress", () => {
  assert.equal(stroke(createPetting(), 0, 600).at(-1), true);
});

test("leaving the head starts the wait again", () => {
  const petting = createPetting();
  stroke(petting, 0, 500);
  petting.move(600, { overHead: false, buttons: 0 });
  assert.equal(petting.move(700, OVER_HEAD), false);
});

test("a pause starts the wait again", () => {
  const petting = createPetting();
  stroke(petting, 0, 500);
  assert.equal(petting.move(2000, OVER_HEAD), false);
});

test("dragging the cat is never a caress", () => {
  assert.ok(!stroke(createPetting(), 0, 2000, { overHead: true, buttons: 1 }).includes(true));
});

test("pressing a button starts the wait again", () => {
  const petting = createPetting();
  stroke(petting, 0, 500);
  petting.reset();
  assert.equal(petting.move(600, OVER_HEAD), false);
});
