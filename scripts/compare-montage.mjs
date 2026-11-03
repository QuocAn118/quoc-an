// Side-by-side source/local screenshot montages for visual comparison.
// Usage: node scripts/compare-montage.mjs <outDir> <srcShot>:<localShot> ...
// Shots are read from docs/research/united-carriers/shots; 3 pairs per output image.
import sharp from "sharp";
import path from "node:path";

const [outDir, ...pairs] = process.argv.slice(2);
const dir = "docs/research/united-carriers/shots";
const W = 720, H = 450, PER = 3;

for (let i = 0; i < pairs.length; i += PER) {
  const chunk = pairs.slice(i, i + PER);
  const tiles = [];
  for (const [row, pair] of chunk.entries()) {
    for (const [col, name] of pair.split(":").entries()) {
      const input = await sharp(path.join(dir, name)).resize(W, H, { fit: "contain", background: "#888" }).png().toBuffer();
      tiles.push({ input, left: col * (W + 8), top: row * (H + 8) });
    }
  }
  const file = path.join(outDir, `cmp-${String(i / PER).padStart(2, "0")}.jpg`);
  await sharp({ create: { width: 2 * W + 8, height: chunk.length * (H + 8), channels: 3, background: "#f0f" } })
    .composite(tiles)
    .jpeg({ quality: 70 })
    .toFile(file);
  console.log(file, chunk.join(" "));
}
