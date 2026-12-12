import assert from "node:assert/strict";
import {
  CURATED_ASR,
  PINNED_COUNT,
  groupModels,
  picksFor,
  pinnedModels,
} from "./catalog";

const languageSets = [["pl", "en"], ["en"], ["pl"], ["de", "fr"], ["ja"]];

for (const langs of languageSets) {
  for (const tier of ["accelerated", "cpu"] as const) {
    const picks = picksFor(langs, () => true);
    const groups = groupModels(langs, tier, CURATED_ASR, picks);
    const pinned = pinnedModels(groups).map((m) => m.id);
    const label = `${langs.join("+")} on ${tier}`;

    assert.equal(
      pinned.length,
      Math.min(PINNED_COUNT, groups.picks.length + groups.others.length),
      `${label}: pins up to ${PINNED_COUNT}`,
    );
    assert.equal(new Set(pinned).size, pinned.length, `${label}: no repeats`);
    // The picks lead, in their order.
    groups.picks.slice(0, PINNED_COUNT).forEach((p, i) => {
      assert.equal(pinned[i], p.model.id, `${label}: pick ${i} first`);
    });
    // Each one speaks every language.
    const partial = new Set(groups.partial.map((r) => r.model.id));
    assert.ok(
      pinned.every((id) => !partial.has(id)),
      `${label}: all languages`,
    );
  }
}

// Polish and English have two picks, so the best value after them fills the third.
const plEn = groupModels(
  ["pl", "en"],
  "accelerated",
  CURATED_ASR,
  picksFor(["pl", "en"], () => true),
);
assert.equal(pinnedModels(plEn).length, 3);
assert.equal(pinnedModels(plEn)[2].id, plEn.others[0].model.id);

console.log("catalog: all assertions passed");
