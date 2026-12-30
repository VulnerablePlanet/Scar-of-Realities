#!/usr/bin/env node
// Construye AI_References/Characters/<personaje>/manifest.json a partir de los
// medios descargados y de sus metadatos individuales.
//
// Uso: node tools/flow_references/build_manifest.mjs [personaje]
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = resolve(HERE, "..", "..");
const character = process.argv[2] ?? "Player";
const base = join(REPO_ROOT, "AI_References", "Characters", character);
const library = JSON.parse(readFileSync(join(base, "prompt_library.json"), "utf8"));
const folders = [...new Set(library.actions.map((action) => action.folder))];

const items = [];
for (const folder of folders) {
  const dir = join(base, folder);
  if (!existsSync(dir)) continue;
  const media = readdirSync(dir)
    .filter((name) => !name.endsWith(".json"))
    .sort();
  for (const file of media) {
    const metaName = file.replace(/\.[^.]+$/, ".json");
    const metaPath = join(dir, metaName);
    const meta = existsSync(metaPath) ? JSON.parse(readFileSync(metaPath, "utf8")) : {};
    const fullPath = join(dir, file);
    items.push({
      id: meta.id ?? file.replace(/\.[^.]+$/, ""),
      action: meta.action ?? null,
      action_es: meta.action_es ?? null,
      folder,
      file: `${folder}/${file}`,
      metadata: existsSync(metaPath) ? `${folder}/${metaName}` : null,
      type: meta.type ?? null,
      model: meta.model ?? null,
      credits_charged: meta.credits_charged ?? null,
      file_bytes: statSync(fullPath).size,
      file_sha256: createHash("sha256").update(readFileSync(fullPath)).digest("hex"),
      width: meta.width ?? null,
      height: meta.height ?? null,
    });
  }
}

// Medios aún sin clasificar (por ejemplo vídeos que el usuario genera fuera de
// flow-mcp y deja en AI_References/.../_incoming).
const incomingDir = join(base, "_incoming");
const incoming = existsSync(incomingDir)
  ? readdirSync(incomingDir)
      .filter((name) => !name.endsWith(".json"))
      .sort()
      .map((file) => {
        const metaPath = join(incomingDir, file.replace(/\.[^.]+$/, ".json"));
        const meta = existsSync(metaPath) ? JSON.parse(readFileSync(metaPath, "utf8")) : {};
        const fullPath = join(incomingDir, file);
        return {
          id: meta.id ?? file.replace(/\.[^.]+$/, ""),
          file: `_incoming/${file}`,
          metadata: existsSync(metaPath) ? `_incoming/${file.replace(/\.[^.]+$/, ".json")}` : null,
          type: meta.type ?? "video",
          status_es: meta.status_es ?? "pendiente de clasificar",
          duration_seconds: meta.duration_seconds ?? null,
          width: meta.width ?? null,
          height: meta.height ?? null,
          file_bytes: statSync(fullPath).size,
          file_sha256: createHash("sha256").update(readFileSync(fullPath)).digest("hex"),
        };
      })
  : [];

const failedDir = join(base, "_runs", "failed");
const failedAttempts = existsSync(failedDir)
  ? readdirSync(failedDir)
      .filter((name) => name.endsWith(".failed.json"))
      .sort()
      .map((name) => {
        let data = {};
        try {
          data = JSON.parse(readFileSync(join(failedDir, name), "utf8"));
        } catch {
          // registro ilegible: se conserva el nombre
        }
        return {
          file: `_runs/failed/${name}`,
          job_id: data.job?.id ?? null,
          status: data.job?.status ?? null,
          credits_charged: data.job?.credits ?? null,
          error: (data.job?.error ?? "").split(/\r?\n/)[0],
        };
      })
  : [];

const manifest = {
  character,
  generated_at: new Date().toISOString(),
  intended_use_es:
    "Biblioteca de referencias visuales para captura de movimiento y retargeting en Unreal Engine. No son animaciones esqueléticas finales.",
  total_media: items.length,
  total_credits_charged: items.reduce((sum, item) => sum + (Number(item.credits_charged) || 0), 0),
  items,
  incoming,
  failed_attempts: failedAttempts,
};
writeFileSync(join(base, "manifest.json"), JSON.stringify(manifest, null, 2));
console.log(
  `manifest.json: ${items.length} medios, ${failedAttempts.length} intentos fallidos, ${manifest.total_credits_charged} créditos cargados`,
);
for (const item of items) console.log(`  - ${item.folder}/${item.id} (${item.type}, ${item.width}x${item.height}, ${item.credits_charged} créditos)`);
for (const item of incoming) console.log(`  - [sin clasificar] ${item.file} (${item.type}, ${item.duration_seconds ?? "?"} s)`);
