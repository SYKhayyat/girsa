import { check } from "./harness.mjs";
import { homeLearning, homeRecent } from "../.tmp-test/home.mjs";

const card = (slug) => ({ slug, he_title: slug, en_title: slug });

export function run() {
  const cards = [card("a"), card("b"), card("a"), card("c"), card("d"), card("e"), card("f")];
  check("recent seforim keep the newest order and each sefer once", homeRecent(cards).map((c) => c.slug), [
    "a",
    "b",
    "c",
    "d",
    "e",
  ]);
  check("the home row caps how many cards it draws", homeRecent(cards, 2).map((c) => c.slug), ["a", "b"]);
  check("no recents is an empty row", homeRecent([]), []);
  check("a zero cap draws nothing", homeRecent(cards, 0), []);

  const luach = {
    today: [{ key: "daf-yomi" }, { key: "mishnah-yomis" }, { key: "third" }, { key: "fourth" }],
  };
  check("home shows today's tracks, capped", homeLearning(luach).map((l) => l.key), [
    "daf-yomi",
    "mishnah-yomis",
    "third",
  ]);
  check("no luach is no tracks, not an invented calendar", homeLearning(null), []);
}
