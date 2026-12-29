#!/usr/bin/env node
// Genera el paquete de prompts de vídeo para Gemini a partir de la biblioteca:
//   - AI_References/Characters/<personaje>/video_prompts.json
//   - AI_References/Characters/<personaje>/VIDEO_PROMPTS.md
//
// Uso: node tools/flow_references/build_video_prompts.mjs [personaje]
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = resolve(HERE, "..", "..");
const character = process.argv[2] ?? "Player";
const base = join(REPO_ROOT, "AI_References", "Characters", character);
const library = JSON.parse(readFileSync(join(base, "prompt_library.json"), "utf8"));

const identityRel = library.identity_reference_image ?? library.identity_portrait;
if (!identityRel || !existsSync(join(REPO_ROOT, identityRel))) {
  console.error(`ERROR: no existe la imagen de referencia ${identityRel}`);
  process.exit(2);
}
const identityAbs = join(REPO_ROOT, identityRel);

const NEGATIVE_PROMPT =
  "subtitles, captions, text, letters, logos, watermark, camera cuts, cutaway, camera movement, zoom, pan, handheld shake, cropped body, head cut off, extra characters, background changes";

const settings = {
  type: "video",
  aspect_ratio: library.defaults.aspect_ratio,
  duration_seconds: library.defaults.duration,
  resolution_recomendada: "720p",
  resolution_borrador: "360p",
  variants: 1,
  model_sugerido_flow: library.defaults.model,
  nota_es:
    "En Gemini (Veo) elige vídeo 16:9, 8 s; adjunta la imagen de referencia como imagen de referencia/ingrediente. En Flow el modelo de vídeo por defecto es Omni 1.2 Flash.",
};

const entries = [];
for (const action of library.actions) {
  for (const variation of action.variations) {
    entries.push({
      id: variation.id,
      action: action.action,
      action_es: action.action_es,
      folder: action.folder,
      label_es: variation.label_es,
      reference_image: identityRel,
      reference_image_absolute: identityAbs,
      character_description_en: library.character_description_en,
      settings,
      negative_prompt_sugerido: NEGATIVE_PROMPT,
      prompt: variation.prompt,
      intended_use_es:
        "Material de referencia para captura de movimiento y retargeting en Unreal Engine. No es una animación esquelética final.",
    });
  }
}

const json = {
  character,
  generated_at: new Date().toISOString(),
  reference_image: identityRel,
  reference_image_absolute: identityAbs,
  note_es:
    "Prompts en inglés listos para pegar en Gemini (vídeo) o en Google Flow. Copia cada prompt tal cual y adjunta la imagen de referencia.",
  total: entries.length,
  prompts: entries,
};
writeFileSync(join(base, "video_prompts.json"), JSON.stringify(json, null, 2));

const lines = [];
lines.push(`# Prompts de vídeo para ${character} — listos para Gemini`);
lines.push("");
lines.push("Biblioteca de referencias de movimiento del personaje principal. **No son animaciones esqueléticas finales**: son material de referencia para mocap y retargeting en Unreal Engine.");
lines.push("");
lines.push("## Imagen de referencia (identidad)");
lines.push("");
lines.push(`- Archivo: \`${identityRel}\``);
lines.push(`- Ruta absoluta: \`${identityAbs}\``);
lines.push("- Tamaño: 2720×1530 (16:9), JPEG. Es la imagen generada en Flow del personaje Player (alienígena humanoide gris, estilo Crash Bandicoot de PS2).");
lines.push("");
lines.push("Adjunta esta imagen como **referencia de identidad** en cada generación. El prompt ya pide mantener exactamente el mismo personaje que la imagen de referencia.");
lines.push("");
lines.push("## Cómo usarlos en Gemini");
lines.push("");
lines.push("1. Elige generación de **vídeo** (Veo) con formato **16:9** y duración **8 segundos** (o la más cercana que permita el modelo).");
lines.push("2. Adjunta la imagen de referencia anterior como imagen/ingrediente de referencia.");
lines.push("3. Copia un prompt completo y pégalo tal cual (están en inglés porque los modelos de vídeo siguen mejor las instrucciones en inglés).");
lines.push("4. Si la interfaz tiene campo de *negative prompt*, usa el sugerido abajo.");
lines.push("5. Genera cada variación por separado: son tomas independientes, no encadenes una con el final de otra.");
lines.push("");
lines.push("**Negative prompt sugerido:**");
lines.push("");
lines.push("```text");
lines.push(NEGATIVE_PROMPT);
lines.push("```");
lines.push("");
lines.push("**Descripción del personaje** (por si necesitas reforzar la identidad al inicio de un prompt):");
lines.push("");
lines.push("```text");
lines.push(library.character_description_en);
lines.push("```");
lines.push("");
lines.push("## Índice de las 14 tomas");
lines.push("");
lines.push("| Carpeta | Acción | Variación | Archivo |");
lines.push("|---|---|---|---|");
for (const e of entries) {
  lines.push(`| \`${e.folder}\` | ${e.action_es} | \`${e.id}\` — ${e.label_es} | \`${e.folder}/${e.id}.mp4\` |`);
}
lines.push("");
lines.push("## Prompts");
lines.push("");
let currentAction = null;
for (const e of entries) {
  if (e.action !== currentAction) {
    currentAction = e.action;
    lines.push(`### ${e.action_es} (\`${e.action}\`) — carpeta \`${e.folder}\``);
    lines.push("");
  }
  lines.push(`#### \`${e.id}\` — ${e.label_es}`);
  lines.push("");
  lines.push("```text");
  lines.push(e.prompt);
  lines.push("```");
  lines.push("");
}
writeFileSync(join(base, "VIDEO_PROMPTS.md"), lines.join("\n"));
console.log(`video_prompts.json y VIDEO_PROMPTS.md: ${entries.length} prompts, referencia ${identityRel}`);
