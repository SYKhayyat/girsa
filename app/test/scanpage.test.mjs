import { check, ok } from "./harness.mjs";
import {
  aspectRatio,
  MAX_RENDER_WIDTH,
  MIN_RENDER_WIDTH,
  quantizedWidth,
  spreadPair,
  WIDTH_STEP,
} from "../.tmp-test/scanpage.mjs";

export function run() {
  check("nesting width stays inside the supported range", quantizedWidth(0), MIN_RENDER_WIDTH);
  check("a tiny viewport gets the minimum readable render", quantizedWidth(200, 1), MIN_RENDER_WIDTH);
  check("a huge viewport is capped", quantizedWidth(9000, 2), MAX_RENDER_WIDTH);

  const a = quantizedWidth(700, 1);
  const b = quantizedWidth(701, 1);
  check("widths in one step share a render", a, b);
  ok("and the shared width is a step boundary", a % WIDTH_STEP === 0);

  const retina = quantizedWidth(700, 2);
  ok("a retina screen asks for more pixels than a standard one", retina > a);
  check("bad device pixel ratios fall back to one", quantizedWidth(700, Number.NaN), a);

  check("aspect ratio is width over height", aspectRatio(1000, 500), 2);
  check("a degenerate page keeps a square placeholder", aspectRatio(0, 500), 1);
  check("a non-finite size keeps a square placeholder", aspectRatio(Number.NaN, 500), 1);

  check("single-page mode shows only the current page", spreadPair(3, 10, false), [3]);
  check("a spread shows the current page and the next", spreadPair(3, 10, true), [3, 4]);
  check("the last page of a spread has no dangling second page", spreadPair(10, 10, true), [10]);
}
