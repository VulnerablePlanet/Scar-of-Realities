#!/usr/bin/env node
// Orquestador de la biblioteca de referencias de movimiento (Google Flow vía flow-mcp).
//
// Uso:
//   node tools/flow_references/flow_references.mjs status
//   node tools/flow_references/flow_references.mjs plan [--type image|video] [--variations first|all]
//        [--resolution 360p|720p]
//   node tools/flow_references/flow_references.mjs generate --authorize --budget <creditos>
//        [--type image|video] [--identity <asset:Player | imagen>] [--reference <asset o imagen>]...
//        [--variations first|all] [--variation <id>] [--resolution 360p|720p] [--duration 8]
//        [--max-credits 60] [--only walk,run] [--allow-duplicate]
//   node tools/flow_references/flow_references.mjs assets
//   node tools/flow_references/flow_references.mjs download --project <carpeta> --assets "titulo1;titulo2"
//   node tools/flow_references/flow_references.mjs new-project --title "Nombre"
//   node tools/flow_references/flow_references.mjs character --name Player
//
// Seguridad: NO gasta créditos salvo con --authorize, comprueba créditos y proyecto abiertos antes de
// generar, limita el gasto por escena (max_credits) y por ejecución (--budget), descarga/organiza por
// acción y nunca sobrescribe un archivo existente.
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { constants as fsConstants, copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve, relative } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = resolve(HERE, "..", "..");

// Mismas variables que usa el servidor registrado en el perfil de Deep Harness.
const FLOW_HOME = process.env.FLOW_MCP_HOME ?? "F:\\tools\\flow-mcp-home";
const FLOW_OUTPUT = process.env.FLOW_MCP_OUTPUT ?? "F:\\tools\\flow-mcp-out";
const SERVER_ENTRY = process.env.FLOW_MCP_ENTRY ?? "F:\\tools\\flow-mcp\\dist\\index.js";

const argv = process.argv.slice(2);
const command = argv[0] ?? "status";

function option(name, fallback = undefined) {
  const index = argv.indexOf(`--${name}`);
  if (index < 0) return fallback;
  const value = argv[index + 1];
  return value !== undefined && !value.startsWith("--") ? value : true;
}
function flag(name) {
  return argv.includes(`--${name}`);
}

const character = String(option("character", "Player"));
const DEST_ROOT = join(REPO_ROOT, "AI_References", "Characters", character);
const LIBRARY_PATH = join(DEST_ROOT, "prompt_library.json");
const library = JSON.parse(readFileSync(LIBRARY_PATH, "utf8"));
const defaults = library.defaults;

// Tipo de medio: "video" (por defecto, cuesta créditos) o "image" (0 créditos).
const mediaType = String(option("type", defaults.type));
const isImage = mediaType === "image";
const imageModel = defaults.image_model ?? "Nano Banana 3";
const resolution = String(option("resolution", defaults.resolution));
const duration = Number(option("duration", defaults.duration));
const maxCredits = Number(option("max-credits", isImage ? 0 : defaults.max_credits));
const variantsMode = String(option("variations", "first"));
const only = option("only", undefined);
const onlySet = typeof only === "string" ? new Set(only.split(",").map((s) => s.trim()).filter(Boolean)) : null;
// Referencias extra: cada `--reference <ruta>` se adjunta además de la identidad.
const extraReferences = [];
for (let i = 0; i < argv.length; i++) {
  if (argv[i] === "--reference" && argv[i + 1] && !argv[i + 1].startsWith("--")) extraReferences.push(argv[i + 1]);
}

function sha256(text) {
  return createHash("sha256").update(text).digest("hex");
}
function fileSha256(path) {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}
function timestamp() {
  return new Date().toISOString();
}

// Créditos estimados por clip.
//
// Cotización observada el 2026-12-29 en esta cuenta (Ultra Plan 20x):
// Omni 1.2 Flash, 16:9, 360p, 8 s, x1 = 50 créditos. El playbook de
// flow-mcp decía 8: la tarifa real cambió. Se escala por segundo y se usa una
// cota conservadora de 3x para 720p (no medido). La cotización real siempre
// la calcula Flow y `max_credits` impide superar el límite por escena.
const OBSERVED_CREDITS_8S_360P = 50;
const UNMEASURED_720P_FACTOR = 3;
function estimateCredits(seconds, res) {
  // Las imágenes con Nano Banana 3 cuestan 0 créditos.
  if (isImage) return 0;
  const base = (OBSERVED_CREDITS_8S_360P * seconds) / 8;
  const scaled = res === "720p" ? base * UNMEASURED_720P_FACTOR : base;
  return Math.ceil(scaled);
}

// Nombre base del archivo por variación: `walk_v1` (vídeo) o `walk_v1_still` (imagen).
function artifactBaseName(variation) {
  return isImage ? `${variation.id}_still` : variation.id;
}

function selectedActions() {
  return library.actions.filter((action) => !onlySet || onlySet.has(action.action));
}

function selectedScenes() {
  const scenes = [];
  const variationId = option("variation", undefined);
  for (const action of selectedActions()) {
    let variations = variantsMode === "all" ? action.variations : action.variations.slice(0, 1);
    if (typeof variationId === "string") {
      variations = action.variations.filter((variation) => variation.id === variationId);
    }
    for (const variation of variations) {
      scenes.push({ action, variation });
    }
  }
  return scenes;
}

// Nombre libre dentro de la carpeta de la acción; nunca pisa un archivo existente.
function freePath(dir, baseName, extension) {
  let candidate = join(dir, `${baseName}${extension}`);
  let n = 2;
  while (existsSync(candidate)) {
    candidate = join(dir, `${baseName}-${n}${extension}`);
    n += 1;
  }
  return candidate;
}

class FlowClient {
  constructor() {
    this.nextId = 1;
    this.pending = new Map();
    this.buffer = "";
    this.stderr = "";
    // Se conecta al servidor dueño de flow-mcp si ya existe (por ejemplo el que
    // lanza Deep Harness en 8787) compartiendo el token de FLOW_MCP_HOME; si no,
    // este proceso pasa a ser el dueño. FLOW_MCP_TAB fija la pestaña de Flow por
    // ID de proyecto: con varias pestañas abiertas, flow-mcp usa la primera que
    // encuentre y conviene fijarla.
    this.child = spawn(process.execPath, [SERVER_ENTRY], {
      env: {
        ...process.env,
        FLOW_MCP_HOME: FLOW_HOME,
        FLOW_MCP_OUTPUT: FLOW_OUTPUT,
        ...(process.env.FLOW_MCP_TAB ? { FLOW_MCP_TAB: process.env.FLOW_MCP_TAB } : {}),
      },
      stdio: ["pipe", "pipe", "pipe"],
    });
    this.child.stdout.on("data", (chunk) => this.onData(chunk));
    this.child.stderr.on("data", (chunk) => {
      this.stderr += chunk.toString("utf8");
    });
  }
  onData(chunk) {
    this.buffer += chunk.toString("utf8");
    let index;
    while ((index = this.buffer.indexOf("\n")) >= 0) {
      const line = this.buffer.slice(0, index).trim();
      this.buffer = this.buffer.slice(index + 1);
      if (!line) continue;
      let message;
      try {
        message = JSON.parse(line);
      } catch {
        continue;
      }
      if (message.id !== undefined && this.pending.has(message.id)) {
        this.pending.get(message.id)(message);
        this.pending.delete(message.id);
      }
    }
  }
  request(method, params, timeoutMs = 180000) {
    const id = this.nextId++;
    return new Promise((resolveRequest, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`Tiempo de espera agotado en ${method}`));
      }, timeoutMs);
      this.pending.set(id, (message) => {
        clearTimeout(timer);
        if (message.error) reject(new Error(`${message.error.message ?? JSON.stringify(message.error)}`));
        else resolveRequest(message.result);
      });
      this.child.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
    });
  }
  async start() {
    await this.request("initialize", {
      protocolVersion: "2025-06-18",
      capabilities: {},
      clientInfo: { name: "scar-flow-references", version: "1.0.0" },
    });
    this.child.stdin.write(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }) + "\n");
  }
  async tool(name, args) {
    const result = await this.request("tools/call", { name, arguments: args });
    const text = result?.content?.map((c) => c.text ?? "").join("\n") ?? "";
    if (result?.isError) throw new Error(`${name}: ${text}`);
    return { data: JSON.parse(text), raw: result };
  }
  close() {
    this.child.kill();
  }
}

function printStatus(status) {
  console.log(`URL: ${status.flow?.url}`);
  console.log(`signedIn (heurística de flow-mcp): ${status.flow?.signedIn}`);
  console.log(`inProject: ${status.flow?.inProject}`);
  if (status.flow?.plan) console.log(`plan: ${status.flow.plan}`);
  if (status.flow?.credits_remaining !== undefined) console.log(`credits_remaining: ${status.flow.credits_remaining}`);
  if (status.flow?.hint) console.log(`hint: ${status.flow.hint}`);
  if (status.flow?.composer) console.log(`composer: ${status.flow.composer}`);
  if (status.pacing) console.log(`pacing: ${status.pacing}`);
  console.log(`output_root: ${status.output_root}`);
  if (status.jobs?.length) {
    console.log(`jobs en cola: ${status.jobs.length}`);
    for (const job of status.jobs)
      console.log(
        `  - ${job.id} ${job.status} ${job.scene ?? ""}${job.progress ? " · " + job.progress : ""}${job.credits !== undefined ? " · " + job.credits + " créditos" : ""}${job.error ? " · ERROR: " + job.error : ""}`,
      );
  }
}

function printPlan(scenes) {
  console.log(`Personaje: ${character}`);
  if (isImage) {
    console.log(`Tipo: imagen (still) | Modelo: ${imageModel} | ${defaults.aspect_ratio} | límite por escena: 0 créditos`);
  } else {
    console.log(`Tipo: vídeo | Modelo: ${defaults.model} | ${resolution} | ${duration} s | límite por escena: ${maxCredits} créditos`);
  }
  console.log(`Variaciones: ${variantsMode} | biblioteca: ${relative(REPO_ROOT, LIBRARY_PATH)}`);
  console.log("");
  console.log("Acción                 | id               | carpeta      | créditos estimados");
  console.log("---------------------- | ---------------- | ------------ | -------------------");
  let total = 0;
  for (const { action, variation } of scenes) {
    const cost = estimateCredits(duration, resolution);
    total += cost;
    console.log(
      `${(action.action_es + " (" + action.action + ")").padEnd(22)} | ${variation.id.padEnd(16)} | ${action.folder.padEnd(12)} | ${cost}`,
    );
  }
  console.log("");
  if (isImage) {
    console.log(`TOTAL: ${scenes.length} imágenes clave, 0 créditos`);
    console.log("(Nano Banana 3: las imágenes cuestan 0 créditos en Flow.)");
  } else {
    console.log(`TOTAL: ${scenes.length} clips, ${total} créditos estimados`);
    console.log(`(Estimación con la cotización observada: 8 s a 360p con Omni 1.2 Flash = 50 créditos; 720p = cota 3x sin medir. La tarifa real la fija Flow.)`);
  }
  if (estimateCredits(duration, resolution) > maxCredits) {
    console.log(`AVISO: el coste estimado por clip (${estimateCredits(duration, resolution)}) supera --max-credits (${maxCredits}): Flow omitiría todas las escenas sin gastar.`);
  }
  return total;
}

// Llama a una herramienta que puede responder `still_working` + task_id y espera
// el resultado con flow_wait dentro del mismo proceso.
async function patientCall(client, name, args) {
  let data = (await client.tool(name, args)).data;
  for (let round = 0; round < 30 && data && data.still_working && data.task_id; round++) {
    const taskId = data.task_id;
    const waited = (await client.tool("flow_wait", { job_ids: [taskId], timeout_seconds: 35 })).data;
    const task = (waited.tasks ?? []).find((t) => t.task_id === taskId);
    if (task && task.status === "done") return task.result;
    if (task && task.status === "failed") throw new Error(`${name}: ${task.error}`);
  }
  return data;
}

// Crea (o abre) un proyecto nuevo en Flow, gratis (0 créditos).
async function runNewProject() {
  const title = String(option("title", "Scar of Realities - Player Animation References"));
  await withClient(async (client) => {
    const data = await patientCall(client, "flow_new_project", { title });
    console.log(JSON.stringify(data, null, 2));
  });
}

// Crea el personaje reutilizable de Flow a partir de la descripción de la biblioteca (gratis).
async function runCharacter() {
  const name = String(option("name", character));
  const describe = String(option("describe", library.character_description_en ?? ""));
  if (!describe) {
    console.error("ERROR: no hay descripción del personaje (character_description_en en la biblioteca).");
    process.exit(2);
  }
  await withClient(async (client) => {
    const data = await patientCall(client, "flow_character", { name, describe });
    console.log(JSON.stringify(data, null, 2));
  });
}

async function runAssets() {
  await withClient(async (client) => {
    const data = await patientCall(client, "flow_assets", {});
    console.log(JSON.stringify(data, null, 2));
  });
}

// Descarga media ya existente en el proyecto de Flow (gratis, sin regenerar).
async function runDownload() {
  const project = String(option("project", "Player_recovered"));
  const titles = String(option("assets", ""))
    .split(";")
    .map((title) => title.trim())
    .filter(Boolean);
  const quality = String(option("quality", "original"));
  if (!titles.length) {
    console.error('ERROR: faltan los títulos: --assets "título1;título2"');
    process.exit(2);
  }
  await withClient(async (client) => {
    const data = await patientCall(client, "flow_download", { project, assets: titles, quality });
    console.log(JSON.stringify(data, null, 2));
  });
}

async function withClient(fn) {
  const client = new FlowClient();
  try {
    await client.start();
    return await fn(client);
  } finally {
    client.close();
  }
}

async function runStatus() {
  await withClient(async (client) => {
    const { data } = await client.tool("flow_status", { detailed: true });
    printStatus(data);
    if (flag("json")) console.log(JSON.stringify({ flow: data.flow, pacing: data.pacing, jobs: data.jobs }, null, 2));
  });
}

async function runGenerate() {
  // Identidad: por defecto el personaje reutilizable de Flow (asset:Player), definido en la
  // biblioteca. También se acepta una ruta absoluta a una imagen local.
  const identity = String(option("identity", library.identity_reference ?? ""));
  const identityIsAsset = identity.startsWith("asset:");
  if (!identity || (!identityIsAsset && !existsSync(identity))) {
    console.error("ERROR: falta una identidad válida: --identity asset:Player o --identity <ruta absoluta a una imagen>.");
    process.exit(2);
  }
  if (!flag("authorize")) {
    console.error("ERROR: se requiere --authorize para iniciar generaciones que consuman créditos.");
    process.exit(2);
  }
  const budget = Number(option("budget", NaN));
  if (!Number.isFinite(budget) || budget < 0) {
    console.error("ERROR: se requiere --budget <créditos máximos de toda la ejecución>.");
    process.exit(2);
  }
  const scenes = selectedScenes();
  if (!scenes.length) {
    console.error("ERROR: no hay escenas seleccionadas.");
    process.exit(2);
  }
  const estimatedTotal = scenes.reduce((sum, _s) => sum + estimateCredits(duration, resolution), 0);
  if (estimatedTotal > budget) {
    console.error(`ERROR: el coste estimado (${estimatedTotal}) supera el presupuesto (${budget}). No se genera nada.`);
    process.exit(2);
  }
  if (estimateCredits(duration, resolution) > maxCredits) {
    console.error(`ERROR: el coste estimado por clip (${estimateCredits(duration, resolution)}) supera --max-credits (${maxCredits}). No se genera nada.`);
    process.exit(2);
  }
  const identityPath = identityIsAsset ? identity : resolve(identity);
  const identityHash = identityIsAsset ? null : fileSha256(identityPath);
  const identityPortrait = join(REPO_ROOT, library.identity_portrait ?? "");

  await withClient(async (client) => {
    // 1. Modelos/plan/créditos: si no hay proyecto abierto o créditos, no se gasta nada.
    const { data: status } = await client.tool("flow_status", { detailed: true });
    printStatus(status);
    if (!status.flow?.inProject) {
      console.error("ERROR: no hay un proyecto de Flow abierto (inicia sesión y abre/crea un proyecto en la ventana de Chrome de flow-mcp). No se genera nada.");
      process.exit(3);
    }
    if (isImage) {
      // Las imágenes (Nano Banana 3) cuestan 0 créditos: no se exige saldo.
      // Cada escena va además con max_credits: 0, así que no puede gastarse nada.
      console.log("Tipo imagen: 0 créditos; no se exige saldo para generar.");
    } else {
      if (typeof status.flow?.credits_remaining !== "number") {
        console.error("ERROR: no se pudieron leer los créditos restantes. No se genera nada.");
        process.exit(3);
      }
      if (estimatedTotal > status.flow.credits_remaining) {
        console.error(`ERROR: el coste estimado (${estimatedTotal}) supera los créditos disponibles (${status.flow.credits_remaining}). No se genera nada.`);
        process.exit(3);
      }
    }

    const runDir = join(DEST_ROOT, "_runs");
    mkdirSync(runDir, { recursive: true });
    const runLogPath = join(runDir, `run-${timestamp().replace(/[:.]/g, "-")}.json`);
    const runLog = {
      started_at: timestamp(),
      character,
      identity_reference: identityPath,
      identity_reference_sha256: identityHash,
      identity_portrait: library.identity_portrait ?? null,
      status_before: status.flow,
      budget,
      estimated_total: estimatedTotal,
      max_credits_per_clip: maxCredits,
      media_type: mediaType,
      model: isImage ? imageModel : defaults.model,
      resolution: isImage ? null : resolution,
      duration_seconds: isImage ? null : duration,
      aspect_ratio: defaults.aspect_ratio,
      extra_references: extraReferences,
      scenes: [],
    };
    const saveRunLog = () => writeFileSync(runLogPath, JSON.stringify(runLog, null, 2));
    saveRunLog();

    // 2. Por cada acción: una llamada a flow_generate con sus escenas (independientes, sin encadenar).
    for (const action of selectedActions()) {
      const pendingScenes = scenes.filter((s) => s.action.action === action.action);
      const destination = join(DEST_ROOT, action.folder);
      mkdirSync(destination, { recursive: true });

      let toGenerate = pendingScenes;
      if (!flag("allow-duplicate")) {
        toGenerate = pendingScenes.filter(({ variation }) => {
          const baseName = artifactBaseName(variation);
          // Solo cuentan los medios (no los .json de metadatos ni los .failed.json).
          const exists = readdirSync(destination).some(
            (f) =>
              !f.endsWith(".json") &&
              (f.startsWith(baseName + ".") || f.startsWith(baseName + "-")),
          );
          if (exists) console.log(`OMITIDO (ya existe): ${action.folder}/${baseName}.*`);
          return !exists;
        });
      }
      if (!toGenerate.length) continue;

      const project = sanitize(`${character}_${action.action}`);
      // Referencias: la identidad principal (por defecto asset:Player) y las extra
      // que el usuario pase con --reference (p. ej. su imagen generada).
      // OJO: un "asset:Nombre" NO es una ruta de archivo y no se resuelve con resolve().
      for (const ref of extraReferences) {
        if (!ref.startsWith("asset:") && !existsSync(resolve(ref))) {
          console.error(`ERROR: no existe la referencia extra ${ref}. No se genera nada.`);
          process.exit(2);
        }
      }
      const references = [
        identityPath,
        ...extraReferences.map((ref) => (ref.startsWith("asset:") ? ref : resolve(ref))),
      ];
      const request = isImage
        ? {
            project,
            max_credits: 0,
            scenes: toGenerate.map(({ variation }) => ({
              prompt: variation.prompt,
              type: "image",
              model: imageModel,
              aspect_ratio: defaults.aspect_ratio,
              max_credits: 0,
              variants: 1,
              reference_images: references,
            })),
          }
        : {
            project,
            max_credits: maxCredits,
            scenes: toGenerate.map(({ variation }) => ({
              prompt: variation.prompt,
              type: "video",
              model: defaults.model,
              aspect_ratio: defaults.aspect_ratio,
              duration,
              resolution,
              max_credits: maxCredits,
              variants: 1,
              reference_images: references,
            })),
          };
      const noun = isImage ? "imagen(es) clave" : "clip(s)";
      console.log(`\n>>> Solicitando ${toGenerate.length} ${noun} de la acción "${action.action_es}"...`);
      const generated = await client.tool("flow_generate", request);
      const jobIds = (generated.data.jobs ?? []).map((job) => job.id);
      runLog.scenes.push({ action: action.action, project, request, generated: generated.data, jobs: [] });
      saveRunLog();
      if (!jobIds.length) {
        console.error(`ERROR: flow_generate no devolvió trabajos para ${action.action}: ${JSON.stringify(generated.data)}`);
        continue;
      }

      // 3. Esperar hasta que terminen (flow_wait se llama varias veces por diseño).
      let waited;
      const deadline = Date.now() + 45 * 60 * 1000;
      while (true) {
        waited = (await client.tool("flow_wait", { job_ids: jobIds, timeout_seconds: 35 })).data;
        if (waited.finished) break;
        if (Date.now() > deadline) {
          console.error("AVISO: se agotó el tiempo de espera (45 min). Los trabajos pueden seguir; consúltalos con flow_status.");
          break;
        }
      }
      runLog.scenes[runLog.scenes.length - 1].waited = waited;
      saveRunLog();

      // 4. Copiar los vídeos a la estructura final + escribir metadatos (sin sobrescribir).
      for (const job of waited.jobs ?? []) {
        const index = jobIds.indexOf(job.id);
        const target = toGenerate[index];
        if (!target) continue;
        const { action: targetAction, variation } = target;
        const files = job.files ?? [];
        if (job.status !== "done" || !files.length) {
          console.error(`FALLÓ ${variation.id}: estado=${job.status} error=${job.error ?? ""} nota=${job.note ?? ""}`);
          const failedPath = freePath(destination, artifactBaseName(variation), ".failed.json");
          writeFileSync(failedPath, JSON.stringify({ job, request_prompt: variation.prompt }, null, 2));
          continue;
        }
        const sourceFile = files[0];
        const extension = sourceFile.slice(sourceFile.lastIndexOf("."));
        const targetVideo = freePath(destination, artifactBaseName(variation), extension);
        try {
          copyFileSync(sourceFile, targetVideo, fsConstants.COPYFILE_EXCL);
        } catch (error) {
          console.error(`ERROR copiando ${sourceFile} -> ${targetVideo}: ${error.message}`);
          continue;
        }
        const metaPath = targetVideo.replace(/\.[^.]+$/, ".json");
        const metadata = {
          id: variation.id,
          action: targetAction.action,
          action_es: targetAction.action_es,
          folder: targetAction.folder,
          label_es: variation.label_es,
          intended_use_es: "Material de referencia para captura de movimiento y retargeting en Unreal Engine. No es una animación esquelética final.",
          prompt_original: variation.prompt,
          prompt_sent_to_flow: job.prompt,
          model: isImage ? imageModel : defaults.model,
          type: mediaType,
          aspect_ratio: defaults.aspect_ratio,
          resolution: isImage ? null : resolution,
          duration_seconds: isImage ? null : duration,
          max_credits_per_clip: maxCredits,
          variants: 1,
          reference_images: references,
          identity_reference: identityPath,
          identity_reference_sha256: identityHash,
          identity_portrait: library.identity_portrait ?? null,
          project,
          job_id: job.id,
          job_status: job.status,
          credits_charged: job.credits,
          attempts: job.attempts,
          note: job.note ?? null,
          generated_at: job.finishedAt ?? timestamp(),
          source_file: sourceFile,
          file: targetVideo.split("\\").pop(),
          file_bytes: statSync(targetVideo).size,
          file_sha256: fileSha256(targetVideo),
        };
        writeFileSync(metaPath, JSON.stringify(metadata, null, 2));
        console.log(`OK ${relative(REPO_ROOT, targetVideo)} (${metadata.file_bytes} bytes, ${job.credits ?? "?"} créditos)`);
      }
    }

    runLog.finished_at = timestamp();
    saveRunLog();
    console.log(`\nRegistro de la ejecución: ${runLogPath}`);
  });
}

function sanitize(text) {
  return text.replace(/[^A-Za-z0-9_\-]/g, "_");
}

if (!["status", "plan", "generate", "assets", "download", "new-project", "character"].includes(command)) {
  console.error(`Comando desconocido: ${command}. Usa status, plan, generate, assets, download, new-project o character.`);
  process.exit(2);
}
if (command === "status") await runStatus();
else if (command === "plan") printPlan(selectedScenes());
else if (command === "assets") await runAssets();
else if (command === "download") await runDownload();
else if (command === "new-project") await runNewProject();
else if (command === "character") await runCharacter();
else await runGenerate();
