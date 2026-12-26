import test from 'node:test';
import assert from 'node:assert/strict';
import {
  addRedactBox,
  deleteRedactBox,
  hitTestRedactBox,
  toWasmRedactRects,
  updateRedactBox,
  type RedactRect
} from './redactBoxes.ts';

test('addRedactBox appends valid boxes and selects the newly added box', () => {
  const initial: RedactRect[] = [{ x: 10, y: 20, w: 100, h: 50 }];
  const res1 = addRedactBox(initial, { x: 150, y: 80, w: 60, h: 40 });
  assert.equal(res1.boxes.length, 2);
  assert.equal(res1.selectedIndex, 1);
  assert.deepEqual(res1.boxes[1], { x: 150, y: 80, w: 60, h: 40 });

  // Too small box is ignored
  const res2 = addRedactBox(res1.boxes, { x: 0, y: 0, w: 5, h: 5 }, 10);
  assert.equal(res2.boxes.length, 2);
  assert.equal(res2.selectedIndex, -1);
});

test('hitTestRedactBox returns topmost matching box index or -1', () => {
  const boxes: RedactRect[] = [
    { x: 10, y: 10, w: 100, h: 100 },
    { x: 50, y: 50, w: 100, h: 100 }
  ];
  // Inside both -> topmost (index 1)
  assert.equal(hitTestRedactBox(boxes, 60, 60), 1);
  // Inside first only
  assert.equal(hitTestRedactBox(boxes, 20, 20), 0);
  // Outside all
  assert.equal(hitTestRedactBox(boxes, 200, 200), -1);
});

test('updateRedactBox updates target box without mutating others', () => {
  const boxes: RedactRect[] = [
    { x: 10, y: 10, w: 50, h: 50 },
    { x: 80, y: 80, w: 60, h: 40 }
  ];
  const updated = updateRedactBox(boxes, 1, { x: 90, w: 75 });
  assert.deepEqual(updated[0], { x: 10, y: 10, w: 50, h: 50 });
  assert.deepEqual(updated[1], { x: 90, y: 80, w: 75, h: 40 });
});

test('deleteRedactBox removes box and adjusts selectedIndex', () => {
  const boxes: RedactRect[] = [
    { x: 10, y: 10, w: 50, h: 50 },
    { x: 80, y: 80, w: 60, h: 40 },
    { x: 160, y: 160, w: 30, h: 30 }
  ];
  const res1 = deleteRedactBox(boxes, 2);
  assert.equal(res1.boxes.length, 2);
  assert.equal(res1.selectedIndex, 1);

  const res2 = deleteRedactBox(res1.boxes, 0);
  assert.equal(res2.boxes.length, 1);
  assert.equal(res2.selectedIndex, 0);

  const res3 = deleteRedactBox(res2.boxes, 0);
  assert.equal(res3.boxes.length, 0);
  assert.equal(res3.selectedIndex, -1);
});

test('toWasmRedactRects maps RedactRect[] to {x, y, width, height}[]', () => {
  const boxes: RedactRect[] = [
    { x: 10.4, y: 20.6, w: 100.2, h: 50.8 },
    { x: 200, y: 150, w: 80, h: 40 }
  ];
  assert.deepEqual(toWasmRedactRects(boxes), [
    { x: 10, y: 21, width: 100, height: 51 },
    { x: 200, y: 150, width: 80, height: 40 }
  ]);
});
