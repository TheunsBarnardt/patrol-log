/**
 * Bump shared Rust app patch version on the `rust` branch.
 * Updates VERSION, workspace Cargo.toml package versions via crates (workspace.package),
 * and crates/shared/src/version.rs
 *
 * Usage: node scripts/bump-rust-version.mjs
 * Skip: SKIP_VERSION_BUMP=1
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = join(__dirname, "..");

if (process.env.SKIP_VERSION_BUMP === "1") {
  console.log("[bump-rust] skipped");
  process.exit(0);
}

function bumpPatch(version) {
  const parts = String(version).trim().split(".").map((n) => Number(n));
  if (parts.length < 3 || parts.some((n) => !Number.isFinite(n))) {
    throw new Error(`Invalid version: ${version}`);
  }
  parts[2] += 1;
  return parts.join(".");
}

const versionPath = join(root, "VERSION");
const current = readFileSync(versionPath, "utf8").trim();
const next = bumpPatch(current);
writeFileSync(versionPath, `${next}\n`);

const cargoToml = join(root, "Cargo.toml");
let cargo = readFileSync(cargoToml, "utf8");
cargo = cargo.replace(
  /\[workspace\.package\]\s*\nversion = "[^"]+"/,
  `[workspace.package]\nversion = "${next}"`,
);
writeFileSync(cargoToml, cargo);

const versionRs = join(root, "crates", "shared", "src", "version.rs");
writeFileSync(
  versionRs,
  `/// Bumped by \`scripts/bump-rust-version.mjs\` on each rust-branch commit.
pub const APP_VERSION: &str = "${next}";
`,
);

console.log(`[bump-rust] ${current} -> ${next}`);
