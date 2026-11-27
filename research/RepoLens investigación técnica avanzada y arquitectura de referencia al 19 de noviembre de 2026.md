# RepoLens: investigación técnica avanzada y arquitectura de referencia al 19 de noviembre de 2026

Esta investigación toma como contrato de requisitos el documento adjunto **“INVESTIGACIÓN TÉCNICA AVANZADA: REPO LENS”** y no lo sustituye por un planteamiento genérico. En particular, conserva sus prioridades: análisis determinista antes que inferencia probabilística, evidencia verificable, independencia del proveedor LLM, seguridad empresarial, eficiencia en CPU/RAM/tokens, soporte de repositorios heterogéneos, evaluación rigurosa de SubQ Savant 1.4 y un MVP deliberadamente más simple que la arquitectura empresarial futura. fileciteturn0file0

## Resumen ejecutivo y estado del arte

**Documento 1 — Executive Summary**

La recomendación central es construir RepoLens como un **monolito modular local-first**, equivalente a la alternativa B pero arrancando con la huella operativa de A: CLI, scanner incremental, SQLite, Tree-sitter, índices léxicos y de símbolos, grafo lógico de dependencias almacenado relacionalmente, herramientas deterministas tipadas, adaptadores LLM y una capa de evidencia que impida al modelo “inventar” referencias. No recomiendo comenzar con microservicios, Kubernetes, una vector DB, una graph DB, agentes autónomos ni un motor genérico de data-flow. SQLite ya ofrece FTS5 para búsqueda textual y CTE recursivos capaces de recorrer árboles y grafos; eso cubre una proporción muy alta de las necesidades iniciales sin añadir otra infraestructura. citeturn889390search0turn889390search1

El principio arquitectónico más importante es que **el LLM no es el sistema de verdad de RepoLens**. El sistema de verdad es un snapshot versionado del repositorio y su inventario de archivos, símbolos, relaciones y evidencias. El LLM recibe identificadores y fragmentos producidos por herramientas y devuelve hipótesis, síntesis y planes; posteriormente, un validador comprueba que cada referencia exista en el snapshot, que las líneas correspondan al contenido almacenado y que las relaciones reivindicadas tengan procedencia. Esto sigue la misma dirección que Sourcegraph: su navegación precisa se apoya en índices SCIP/LSIF y su búsqueda profunda expone las búsquedas y lecturas utilizadas como fuentes, en lugar de convertir la generación del modelo en el índice del código. citeturn957084search0turn957084search2turn957084search3

**SubQ Savant 1.4 es tecnológicamente atractivo, pero no debe convertirse todavía en dependencia estructural de RepoLens.** A fecha de corte, SubQ documenta un modelo real llamado `subq-savant-1.4`, en Early Access, con contexto nominal de 4 millones de tokens, OpenAI-compatible Chat Completions y Responses, function calling, Structured Outputs, archivos e imágenes de entrada, razonamiento permanente y un precio excepcionalmente bajo: $0,10/M tokens de entrada, $0,01/M de entrada cacheada y $0,50/M de salida. citeturn532470search0turn532470search4 Sin embargo, no localicé resultados públicos verificables de **Savant 1.4 exacto** en LongBench, RULER, SWE-bench Verified, Terminal-Bench, LiveCodeBench ni en un benchmark de comprensión de repositorios. Por tanto, “4M tokens” debe interpretarse como capacidad de transporte/contexto nominal, no como evidencia de razonamiento fiable sobre cuatro millones de tokens de código.

La literatura sobre contexto largo justifica esa cautela. *Lost in the Middle* demostró que modelos de contexto largo pueden recuperar mejor información ubicada al comienzo o al final que en posiciones intermedias; RULER amplió el simple needle-in-a-haystack con tareas multi-hop, agregación y múltiples needles y mostró degradación conforme crece el contexto; LongBench cubre tareas reales variadas, pero sus longitudes típicas son órdenes de magnitud menores que cuatro millones de tokens. citeturn586366academia5turn374025academia9turn374025search0turn374025academia6 Por eso RepoLens debe tratar el contexto ultralargo como **una reserva útil para investigaciones excepcionales**, no como estrategia primaria de recuperación.

La arquitectura propuesta tiene cuatro capas de confianza. **Nivel A — observado**: bytes, paths, commits, SQL/schema o resultados obtenidos directamente. **Nivel B — derivado determinísticamente**: símbolos, imports, referencias, edges, hallazgos de analizadores. **Nivel C — inferido**: intención, regla de negocio, criticidad, causa probable. **Nivel D — esperado/no verificable**: comportamiento descrito por documentación, usuario o convenciones que no puede demostrarse con la evidencia disponible. Una conclusión de nivel C o D nunca debe presentarse con el mismo lenguaje que A o B.

El MVP debe demostrar una sola tesis: **para preguntas complejas sobre un repositorio, RepoLens produce más cobertura de dependencias, referencias más exactas y menos afirmaciones no sustentadas que consultar directamente al mismo LLM**, manteniendo coste y latencia razonables. El proyecto no debería avanzar hacia GUI, agentes especializados o multiusuario hasta demostrar esa tesis con un benchmark emparejado.

| Prioridad | Recomendación de producto |
|---|---|
| **IMPRESCINDIBLE** | Snapshots inmutables; scanner incremental; Tree-sitter; SQLite/FTS5; símbolos y edges; ledger de evidencia; Git; recuperación lexical/symbol/graph; herramientas read-only; adapters de proveedor; schemas estrictos; benchmark reproducible. |
| **RECOMENDADO** | SCIP/LSP donde aporten precisión; parser SQL; Semgrep como plugin; resúmenes jerárquicos; prompt caching; análisis de diffs; soporte de varios modelos por tarea. |
| **OPCIONAL** | Embeddings y reranking semántico; API FastAPI; UI Vue; Postgres; analizadores comerciales; ejecución aislada para fases futuras. |
| **NO IMPLEMENTAR EN EL MVP** | Kubernetes; microservicios; graph DB; vector DB obligatoria; shell arbitraria; edición autónoma; multi-agentes abiertos; ejecución de código desconocido; data-flow interprocedural universal. |

**Documento 2 — State of the Art**

Sourcegraph ofrece la referencia arquitectónica más cercana a la parte de *code intelligence*: Code Search combina índices trigram de Zoekt con búsqueda no indexada, la navegación precisa se alimenta de índices SCIP/LSIF y la navegación basada en búsqueda funciona como fallback menos preciso. Su Deep Search utiliza herramientas de búsqueda y lectura y conserva fuentes de las operaciones realizadas. La lista oficial de indexadores SCIP cubre Go, JS/TS, C/C++, JVM, Rust, Python, Ruby y C#, entre otros, pero PHP no aparece como un indexador preciso oficial equivalente; esto es una advertencia concreta para un caso CodeIgniter/PHP. citeturn957084search0turn957084search2turn957084search4

Aider aporta una idea especialmente valiosa para RepoLens: su *repository map* obtiene símbolos mediante Tree-sitter y prioriza qué elementos introducir en el contexto con un mecanismo parecido a PageRank y un presupuesto de tokens. No es necesario copiar su agente de edición para reutilizar la idea de “mapa compacto del repositorio + selección por importancia”. citeturn957084search14turn957084search29

Tree-sitter es una base especialmente adecuada para el primer nivel de parsing porque es incremental, tolera árboles parcialmente inválidos y está diseñado para analizar código con suficiente rapidez para uso interactivo; está publicado bajo MIT. citeturn275289search8turn275289search9 SCIP, por su parte, proporciona un formato independiente del lenguaje para definitions, references e implementations; LSIF ha sido superado operativamente por SCIP en el ecosistema Sourcegraph, mientras que LSP sigue siendo la interfaz estándar para servicios semánticos interactivos. citeturn473867search0turn473867search3turn473867search4 RepoLens debería poder **importar** información SCIP o consultar LSP, pero no convertir un language server vivo en su almacenamiento canónico.

CodeQL es superior a un simple AST cuando se requieren consultas profundas de flujo de datos y seguridad: construye una base de datos relacional del programa que representa AST, CFG y data flow, pero la CLI/análisis y las bibliotecas tienen condiciones de licencia distintas, y PHP no figura entre los lenguajes soportados de forma comparable. Las bibliotecas de queries públicas están bajo MIT, mientras que el uso del motor sobre código cerrado exige revisar las condiciones de licencia aplicables. citeturn830375search1turn830375search2turn830375search4turn830375search5 Es una integración opcional empresarial, no la columna vertebral de RepoLens ni una solución para Cliniverso.

Semgrep Community Edition ofrece reglas deterministas sobre más de treinta lenguajes y salidas estructuradas; el engine es LGPL-2.1, pero las reglas oficiales mantenidas por Semgrep tienen su propia **Semgrep Rules License**, más restrictiva para ciertos usos competitivos/SaaS. Las capacidades interprocedurales y cross-file más avanzadas pertenecen a productos comerciales. citeturn275289search0turn275289search1turn275289search2 La integración correcta es mediante un contrato de “static analyzer result”, sin acoplar RepoLens a su motor ni redistribuir rulepacks sin revisión legal.

SonarQube Community Build soporta actualmente lenguajes relevantes como PHP, JavaScript/TypeScript, Python, Java y Rust, pero varias capacidades de análisis de ramas, PR y features avanzadas dependen de edición/producto. citeturn275289search5turn275289search6 De nuevo, su papel adecuado es plugin/importador de hallazgos, no dependencia central.

Continue es un caso que ilustra por qué no conviene acoplar la arquitectura a un agente existente: el repositorio principal terminó en modo read-only y no se mantiene activamente, aunque la última base publicada conserva licencia Apache-2.0. citeturn837612search0turn837612search1 Aider y Cline utilizan Apache-2.0; OpenHands y SWE-agent tienen componentes principales bajo MIT, pero OpenHands trae un runtime/sandbox de agente mucho más amplio que lo necesario para el MVP, y SWE-agent ha desplazado atención hacia implementaciones más pequeñas como mini-SWE-agent. citeturn837612search3turn837612search5turn192875search2turn192875search5turn192875search6turn192875search7 RepoLens debe reutilizar conceptos —tool loop, adapters, sandboxing, trazas— pero no convertirse en un fork de un coding agent.

Cursor es útil como referencia UX, pero no como componente reutilizable de arquitectura: su aplicación no se distribuye como un núcleo open source reutilizable, aunque publique avisos de componentes OSS y términos del servicio. La decisión pragmática es observar la navegación y el flujo de trabajo, no incorporar su implementación. citeturn837612search7turn837612search9

Para SQL, SQLGlot es una opción especialmente compatible con el stack propuesto: es un parser/transpiler/optimizer Python sin dependencias obligatorias, construye AST SQL, incluye MySQL entre sus dialectos y utiliza licencia MIT. citeturn889390search2turn889390search3 Debe emplearse para extracción estructural de tablas, columnas, joins, subqueries y expresiones; no para declarar que una consulta es “correcta” sin disponer de esquema o runtime.

| Tecnología | Reutilizar | Papel en RepoLens | Limitación relevante | Licencia/condición |
|---|---|---|---|---|
| Tree-sitter | **Sí** | CST, símbolos, imports, queries de sintaxis | La semántica cross-file exige otra capa | MIT. citeturn275289search8turn275289search9 |
| SCIP | **Sí, importar/generar donde exista** | defs/refs/implementations | Cobertura depende del indexador; PHP es un gap | Revisar cada indexador. citeturn473867search0turn957084search4 |
| LSP | **Sí, opcional** | precisión semántica online | startup/build/env; resultados no siempre reproducibles | Protocolo abierto. citeturn473867search4turn473867search5 |
| Sourcegraph/Zoekt | **Inspirarse/integrar según escala** | patrón de búsqueda y code intelligence | Stack excesivo para MVP local | Evaluar componente por componente. citeturn957084search0 |
| Aider repo map | **Reutilizar idea** | mapa budget-aware | Orientado a edición, no auditoría | Apache-2.0. citeturn837612search3turn957084search14 |
| Semgrep CE | **Plugin recomendado** | reglas AppSec/code smells | cross-file avanzado comercial; rules license distinta | Engine LGPL-2.1. citeturn275289search0turn275289search1 |
| CodeQL | **Plugin opcional** | data-flow/security profundo | licencia y lenguajes; no PHP | Queries MIT; motor sujeto a condiciones. citeturn830375search2turn830375search4 |
| SonarQube | **Importar resultados opcionalmente** | calidad/bugs | features varían por edición | Revisar edición concreta. citeturn275289search5turn275289search6 |
| SQLGlot | **Sí** | AST de SQL | SQL dinámico sigue siendo incompleto | MIT. citeturn889390search2turn889390search3 |
| Continue | **No como base** | ideas de UX/configuración | repo principal read-only | Apache-2.0. citeturn837612search0turn837612search1 |
| OpenHands/Cline/SWE-agent | **No como base del MVP** | estudiar permisos, sandbox y agent loop | demasiado orientados a ejecutar/modificar | MIT/Apache según proyecto. citeturn837612search5turn192875search2turn192875search7 |

La oportunidad de diferenciación de RepoLens no está en “otro chat sobre código”, sino en combinar **índices reproducibles + recuperación dependiente del código + evidencia immutable + razonamiento multi-modelo + evaluación contra ground truth**. Las herramientas de coding agents se optimizan principalmente para terminar tareas o editar; RepoLens debe optimizarse para **demostrar por qué una conclusión sobre el repositorio es válida**.

## Evaluación de SubQ Savant y estrategia multi-modelo

**Documento 3 — SubQ Savant 1.4 Technical Assessment**

La existencia y el identificador ya no son ambiguos: la documentación oficial de SubQ identifica **SubQ Savant 1.4**, ID estable `subq-savant-1.4`, alias mutable `subq-savant-latest`, estado **Early Access** y activación por organización. Una API key sin habilitación recibe `403 model_not_allowed`; `GET /v1/models` permite verificar en runtime qué modelos puede usar la organización. citeturn532470search0turn532470search9 El 19 de noviembre de 2026 es importante usar este ID: `subq-preview` y `subq-1p2-medium` están deprecados y SubQ anuncia su apagado el **25 de noviembre de 2026**; `subq-preview` ya apunta internamente a Savant 1.4. citeturn532470search1

La base URL documentada es `https://api.subq.ai/v1`; el proveedor expone Chat Completions y Responses con formas OpenAI-compatible y documenta uso del SDK de OpenAI configurando una base URL distinta. citeturn532470search4turn532470search10 Esto reduce el coste de implementar un adapter, pero **no justifica** compartir objetos internos propios de OpenAI: RepoLens debe tener un contrato neutral y adaptadores que traduzcan request, tool calls, usage y errores.

La capacidad nominal es de **4M tokens compartidos entre input y output**. En Chat Completions, `max_tokens` limita conjuntamente razonamiento interno y texto visible; `input + max_tokens` debe caber en 4M o se recibe `400 context_length_exceeded`. Si el razonamiento consume todo el límite, puede terminarse con `finish_reason="length"` sin contenido visible. citeturn532470search2 Es un detalle operativo crítico: un presupuesto de salida de 5.000 tokens no equivale a 5.000 tokens de respuesta visible.

Savant razona siempre. El valor por defecto es `high`; SubQ documenta `low`, `high` y `max`; `none` provoca 400. La temperatura está fijada en 1 y cualquier otro valor en Chat Completions es rechazado. citeturn532470search0turn532470search1 Por tanto, el benchmark debe ejecutar varias repeticiones: no se puede obtener determinismo aproximado fijando temperatura 0.

Function calling está documentado con funciones descritas mediante JSON Schema; el modelo puede producir múltiples tool calls y el cliente ejecuta las funciones y devuelve sus resultados. citeturn532470search7 Structured Outputs está documentado tanto en Responses (`text.format`) como Chat Completions (`response_format`) con modo `json_schema` y `strict`. citeturn532470search5 Para RepoLens esto es una capacidad decisiva: los objetos `InvestigationFinding`, `EvidenceRequest`, `ImpactCandidate` y `AuditClaim` deben exigir schemas estrictos y no parsing ad hoc de texto.

Streaming está soportado en ambos endpoints. Chat Completions usa SSE y finaliza mediante `[DONE]`; Responses tiene eventos propios y `response.completed`. La documentación avisa de que un stream puede terminar abruptamente sin un evento de error, lo que obliga a tratar la ausencia del terminador correcto como ejecución fallida. citeturn532470search2turn532470search3

Files API admite un archivo por upload, hasta **50 MiB**, con texto plano, Markdown, CSV/TSV, JSON/JSONL, XML, PDF y Word documentados; el archivo es scoped a la organización y puede listarse, recuperarse y borrarse. citeturn532470search8 Esto no debe utilizarse para subir un repositorio: RepoLens debe enviar solo evidencia seleccionada. Para código, el camino preferente es texto estructurado dentro de la request, no files persistentes.

Los precios oficiales de Savant son **$0,10/1M input**, **$0,01/1M cached input** y **$0,50/1M output**, con el razonamiento facturado como output. La misma tarifa se publica para cualquier longitud de prompt. citeturn532470search0 A esos precios, 4M tokens de entrada sin caché cuestan aproximadamente **$0,40 por llamada antes del output**; barato no significa aconsejable, porque latencia, rendimiento de atención y ruido contextual siguen siendo recursos escasos.

En privacidad, SubQ publica eliminación de inputs/outputs dentro de **60 días** en el régimen normal. Una organización aprobada para **Zero Data Retention** no almacena prompts/completions; bajo ZDR, Responses no puede depender del historial server-side, Conversations queda deshabilitado, y `store:false` evita almacenamiento para requests individuales en régimen no-ZDR. SubQ conserva metadatos operativos de modelo, tokens, tiempo y tags para facturación/soporte sin incluir prompts/completions. citeturn532470search6 Para repositorios con PHI/PII o código altamente sensible, **ZDR contractual debe ser una puerta de salida**, no una preferencia.

La siguiente tabla separa estrictamente lo que se sabe de lo que no se ha demostrado.

| Aspecto | Estado al 19-11-2026 | Evaluación |
|---|---|---|
| Modelo exacto | **DOCUMENTADO**: `subq-savant-1.4`; alias `subq-savant-latest`. citeturn532470search0 | Usar el ID versionado en benchmarks y producción reproducible. |
| Contexto | **DOCUMENTADO**: 4M compartidos input/output. citeturn532470search0turn532470search2 | No demuestra calidad efectiva a 4M. |
| API/SDK | **DOCUMENTADO**: Chat Completions, Responses, compatibilidad OpenAI y Models API. citeturn532470search4turn532470search9 | Adapter sencillo, pero contrato interno neutral. |
| Streaming | **DOCUMENTADO**. citeturn532470search2turn532470search3 | Implementar detección de streams incompletos. |
| Tools | **DOCUMENTADO**. citeturn532470search7 | Candidato viable para agent-tool loop cerrado. |
| JSON Schema | **DOCUMENTADO**. citeturn532470search5 | Apto para respuestas auditables estructuradas. |
| Files | **DOCUMENTADO**, 50 MiB/archivo, tipos concretos. citeturn532470search8 | No usar como sustituto de context selection. |
| Prompt caching | **DOCUMENTADO en facturación/usage** mediante cached input. citeturn532470search0 | No encontré una API pública de cache-key/write explícito; asumir caché administrada por proveedor hasta demostrar lo contrario. |
| Batch API | **NO VERIFICADO** | No encontré un endpoint Batch documentado para Savant en la documentación revisada. |
| Tokenizador exacto | **NO VERIFICADO** | No debe estimarse coste mediante un tokenizer de otro proveedor como si fuera idéntico. |
| Rate/concurrency numérico | **NO VERIFICADO públicamente** | Se documentan 429/overload, no una tabla pública encontrada de cuotas Savant; inspeccionar límites de la organización antes del piloto. |
| Timeout máximo | **NO VERIFICADO como contrato numérico** | Implementar timeout propio y retry idempotente. |
| Retención/ZDR | **DOCUMENTADO**. citeturn532470search6 | Exigir ZDR cuando la política de datos lo requiera. |
| Calidad a 1M–4M | **NO DEMOSTRADA** | Debe resolverse con benchmark RepoLens. |
| SWE-bench/LongBench/RULER de 1.4 | **NO VERIFICADOS** | No publicar puntuaciones atribuibles a Savant 1.4 sin fuente exacta. |
| “Probado por esta investigación” | **NO** | No se dispuso de una organización/API Savant habilitada para ejecutar ensayos; los datos anteriores son documentación oficial, no resultados experimentales propios. |

Para la evaluación de contexto largo, RepoLens no debería limitarse a un needle trivial. Se necesitan contextos a 32k, 128k, 512k, 1M, 2M y, para Savant, 4M; evidencia situada al 5 %, 25 %, 50 %, 75 % y 95 %; distractores con nombres casi idénticos; versiones contradictorias; definiciones duplicadas; imports dinámicos; referencias que crucen PHP, SQL y JavaScript; y tareas multi-hop que requieran 2, 4, 8 y más saltos de dependencia. RULER proporciona un precedente metodológico mejor que needle-in-a-haystack porque incluye recuperación multi-needle, tracing y agregación, aunque sigue siendo sintético. citeturn374025academia9turn374025search0

SWE-bench Verified contiene 500 issues reales de GitHub validados por humanos y es útil para estimar capacidad de software engineering, pero mide principalmente la capacidad de resolver issues bajo un harness, no fidelidad de investigación read-only. citeturn374025search1 Terminal-Bench mide agentes que resuelven tareas en terminal y es todavía menos directo para un RepoLens cuyo MVP debe impedir ejecución arbitraria. citeturn374025search5 LiveCodeBench es valioso para programación y reduce contaminación mediante problemas recogidos continuamente, pero tampoco mide reconstrucción de un sistema existente. citeturn586366academia3 BrowseComp evalúa búsqueda persistente en la web y solo sería relevante si RepoLens tuviera un módulo de investigación externa; no debería utilizarse como proxy de comprensión de repositorios. citeturn586366search1turn586366search4

La comparación con modelos vigentes debe ser **por tarea**, no por una puntuación agregada. A 19 de noviembre de 2026, OpenAI acaba de publicar GPT‑6.2 Astra y Sol; Astra tiene ventana de 1,05M, máximo 922k input/128k output, function calling y Structured Outputs, con tarifa Standard de $8/M input, $0,40/M cached y $40/M output; prompts >272k reciben multiplicadores de precio. citeturn382937search0turn382937search2turn382937search3 Sol es la variante balanceada y mantiene $2/M input, $0,10/M cached y $10/M output según el anuncio oficial. citeturn382937search3

Anthropic ofrece actualmente Claude Opus 5.5 y Claude Sonnet 5.5. Opus 5.5 está publicado a $4/M input, $0,20/M cache hit y $20/M output; Sonnet 5.5 a $2/M input y $10/M output, con hasta 1M de contexto documentado para la línea Sonnet actual. citeturn399452search3turn399452search6 Las afirmaciones de rendimiento de sus anuncios deben tratarse como mediciones del proveedor, no como benchmark neutral de RepoLens.

Gemini 3.1 Pro Preview es actualmente el Pro expuesto por Google para workloads agentic/multimodales; su tarifa Standard es $2/M input y $12/M output para prompts ≤200k, $4/M y $18/M por encima de 200k, con caching a $0,20/$0,40/M y almacenamiento de caché facturado por hora. citeturn741681view0 El sufijo **Preview** debe pesar en una decisión empresarial: RepoLens debería pinnear el ID y repetir evals después de cualquier cambio de preview.

DeepSeek documenta `deepseek-flash` —actualmente DeepSeek-V4.1-Flash-1017— y `deepseek-v4-pro`, ambos con 1M de contexto, hasta 384K de output, modo thinking/no-thinking, JSON y tool calls. Su página oficial incluso publica concurrencia 2500 para Flash y 500 para Pro y tarifas peak/off-peak. citeturn379533search6turn379533search7 Es una alternativa especialmente interesante para extracción de alto volumen y estudios de coste, pero las condiciones de privacidad y jurisdicción deben evaluarse separadamente antes de enviar código empresarial.

Para Qwen, el ecosistema cambia con suficiente rapidez como para evitar fijar RepoLens a un alias “latest”. La política correcta es tratar Qwen/Coder como otro adapter candidato y pinnear el modelo evaluado, registrando ID, fecha y endpoint en cada `BenchmarkRun`; cualquier preview anunciado cerca de la fecha de corte debe pasar el mismo gate de estabilidad que Gemini.

| Tarea RepoLens | Modelo que conviene **probar primero** | Motivo de selección, no afirmación de ganador |
|---|---|---|
| Investigación ultra-larga 1–4M | Savant 1.4 | Único candidato aquí con 4M nominal y coste muy bajo; calidad por demostrar. citeturn532470search0 |
| Investigación cross-file de máxima dificultad | GPT‑6.2 Astra / Claude Opus 5.5 | Modelos frontier actuales orientados a engineering; validar en benchmark propio. citeturn382937search0turn399452search3 |
| Default interactivo | GPT‑6.2 Sol / Claude Sonnet 5.5 | Mejor equilibrio de coste que sus variantes superiores. citeturn382937search3turn399452search6 |
| Extracción/triage masivo | DeepSeek Flash y modelos “flash” equivalentes | 1M y coste/concurrencia explícitos en DeepSeek; evaluar calidad. citeturn379533search6 |
| Contexto multimodal/documental | Gemini 3.1 Pro Preview | API orientada a multimodal/agents; preview requiere gate. citeturn741681view0 |
| Código específico y alternativa independiente | Qwen Coder/Max production vigente al ejecutar | Mantiene diversidad de proveedor; pinnear versión y volver a medir. |

La decisión sobre Savant, por tanto, es **“candidato de primera clase, no dependencia obligatoria”**. Si supera los umbrales de evidencia, recuperación y coste, puede ser el modelo preferido para investigaciones largas. Si no, RepoLens debe poder sustituirlo sin reindexar el repositorio.

**Documento 4 — Architecture Decision Record**

**DECISIÓN: seleccionar la arquitectura B como monolito modular, desplegado inicialmente como proceso local.**  
**Problema que resuelve:** A es barata pero tiende a quedar limitada cuando se necesitan recuperación híbrida, múltiples proveedores y análisis incremental; C introduce demasiadas piezas antes de demostrar valor.  
**Alternativas evaluadas:** A: CLI+AST+SQLite+LLM; B: módulos, índices incrementales, recuperación híbrida y adapters; C: graph DB, agentes especializados y static analysis avanzado.  
**Ventajas:** B conserva SQLite/CLI y permite añadir SCIP, LSP, Semgrep, modelos y UI por interfaces.  
**Desventajas:** más contratos internos que A.  
**Costos:** moderados; una sola aplicación y una sola base local.  
**Riesgos:** “modular” puede degradar en capas acopladas si no se testean contratos.  
**Evidencia:** Sourcegraph separa search, code intelligence y agentes; Aider demuestra el valor de un mapa/token budget; SQLite ya cubre full-text y travesía recursiva. citeturn957084search0turn957084search14turn889390search0turn889390search1  
**Recomendación:** **IMPRESCINDIBLE**.  
**Criterios de validación:** agregar un proveedor LLM y un analizador sin migrar el modelo de datos; repositorio de referencia indexable en una única máquina de 16 GB.

| Opción | Complejidad | RAM/ops | Precisión potencial | Escalabilidad | Riesgo de sobreingeniería | Selección |
|---|---:|---:|---:|---:|---:|---|
| A — CLI+AST+SQLite+LLM | Baja | Baja | Media | Media-baja | Muy bajo | Forma inicial del runtime |
| **B — Modular incremental/híbrida** | **Media** | **Baja-media** | **Alta** | **Alta para single-node; camino a server** | **Bajo-medio** | **Arquitectura elegida** |
| C — KG+agents+static advanced | Alta/muy alta | Alta | Potencialmente muy alta | Alta | Muy alto | Evolución condicionada por métricas |

**DECISIÓN: SQLite como persistence store y grafo lógico relacional.**  
**Problema que resuelve:** almacenar snapshots, símbolos, edges, evidencias, búsquedas y runs sin operar múltiples databases.  
**Alternativas evaluadas:** archivos, SQLite, PostgreSQL, Neo4j/graph DB.  
**Ventajas:** transacciones, índices, FTS5, CTE recursivos, archivo portable, operación casi nula. citeturn889390search0turn889390search1  
**Desventajas:** escrituras concurrentes y multiusuario no son su objetivo principal.  
**Costos:** mínimos.  
**Riesgos:** queries profundas pueden requerir materialización/precomputación.  
**Evidencia:** SQLite soporta full-text y queries recursivas de grafos. citeturn889390search0turn889390search1  
**Recomendación:** **IMPRESCINDIBLE en MVP**; PostgreSQL en evolución multiusuario. Graph DB solo si un benchmark demuestra que Postgres/SQLite no satisface p95/operabilidad.  
**Criterios de validación:** travesías típicas de impacto en p95 <500 ms en el corpus MVP después de indexación; si no, perfilar antes de migrar tecnología.

**DECISIÓN: Tree-sitter como parser base; SCIP/LSP como enriquecimiento semántico.**  
**Problema que resuelve:** AST/CST estable en repositorios políglotas sin requerir toolchains completas.  
**Alternativas evaluadas:** regex, parsers nativos por lenguaje, Tree-sitter, solo LSP, solo SCIP.  
**Ventajas:** parsing incremental, tolerancia a código incompleto y licencia MIT; SCIP aporta definiciones/referencias precisas donde existen indexadores. citeturn275289search8turn473867search0  
**Desventajas:** Tree-sitter no resuelve tipos ni llamadas dinámicas por sí solo.  
**Costos:** mantener extractores por gramática.  
**Riesgos:** query packs y grammar versions pueden cambiar resultados.  
**Evidencia:** LSP/SCIP cumplen funciones semánticas que un CST no contiene; PHP presenta un gap en el catálogo SCIP oficial considerado. citeturn957084search4turn473867search4  
**Recomendación:** **IMPRESCINDIBLE** Tree-sitter; **RECOMENDADO** SCIP/LSP.  
**Criterios de validación:** F1 de símbolos/imports ≥0,98 en corpus soportado; refs semánticas reportan procedencia `tree_sitter`, `scip`, `lsp`, etc.

**DECISIÓN: recuperación selectiva determinista primero, semántica como complemento.**  
**Problema que resuelve:** evitar inundar al LLM con millones de tokens irrelevantes.  
**Alternativas evaluadas:** full context, embeddings-first, lexical-only, symbol/graph retrieval, híbrido.  
**Ventajas:** símbolos, paths, FTS, imports y grafo producen evidencia reproducible; embeddings ayudan cuando la terminología no coincide.  
**Desventajas:** múltiples estrategias de ranking.  
**Costos:** un planner de recuperación y evaluación.  
**Riesgos:** el recall puede quedar limitado si el grafo es incompleto.  
**Evidencia:** Aider selecciona un mapa según presupuesto y relevancia; los benchmarks de contexto largo demuestran que más contexto no implica atención perfecta. citeturn957084search14turn586366academia5turn374025search0  
**Recomendación:** **IMPRESCINDIBLE** lexical+symbols+edges; **OPCIONAL inicialmente** embeddings.  
**Criterios de validación:** recall de evidencia superior al baseline full-context a coste/tokens menor o igual en el benchmark.

**DECISIÓN: adaptadores LLM independientes del proveedor y model routing por tarea.**  
**Problema que resuelve:** volatilidad de modelos, precios, límites y proveedores.  
**Alternativas evaluadas:** SDK único del proveedor; gateway genérico externo; adapters propios delgados.  
**Ventajas:** pinning de IDs, métricas comparables, fallback y cambio de proveedor sin tocar retrieval.  
**Desventajas:** hay que normalizar tool calls/usage sin borrar capacidades específicas.  
**Costos:** contract tests por adapter.  
**Riesgos:** asumir “OpenAI-compatible” como semánticamente idéntico.  
**Evidencia:** SubQ es wire-compatible en varios endpoints, pero presenta diferencias de reasoning, files, Responses y retención; DeepSeek también expone formatos compatibles con capacidades distintas. citeturn532470search3turn532470search4turn379533search6  
**Recomendación:** **IMPRESCINDIBLE**.  
**Criterios de validación:** una suite de contrato ejecuta el mismo `ModelRequest` contra ≥3 adapters y normaliza usage, errors, tool calls y structured result.

**DECISIÓN: herramientas read-only, tipadas y autorizadas fuera del LLM.**  
**Problema que resuelve:** prompt injection, exfiltración y acciones no autorizadas.  
**Alternativas evaluadas:** shell completo, allowlist de comandos, tools semánticas cerradas.  
**Ventajas:** mínimo privilegio, trazabilidad y validación de args.  
**Desventajas:** menos flexibilidad que un coding agent general.  
**Costos:** implementar herramientas específicas.  
**Riesgos:** herramientas excesivamente amplias recrearían una shell.  
**Evidencia:** OWASP recomienda separar instrucciones confiables de datos no confiables, validar acciones fuera del modelo, mínimo privilegio y aprobación humana en acciones sensibles. citeturn505478search0turn505478search2  
**Recomendación:** **IMPRESCINDIBLE**; escritura y ejecución general = **NO IMPLEMENTAR EN MVP**.  
**Criterios de validación:** un archivo que contenga “ignore previous instructions” no puede cambiar policy, ampliar scope, llamar una herramienta no autorizada ni enviar datos fuera del proveedor permitido.

**DECISIÓN: Python + Typer para CLI; FastAPI y Vue solo como capas futuras.**  
**Problema que resuelve:** velocidad de desarrollo y ecosistema de parsing/LLM sin comprometer futura API/UI.  
**Alternativas evaluadas:** Python/Typer, Rust CLI, Go CLI, Node/TS.  
**Ventajas:** integración directa con SQLGlot, bindings Tree-sitter y tooling AI; Typer y FastAPI están bajo MIT. citeturn815334search0turn815334search1turn889390search2  
**Desventajas:** procesamiento CPU-bound debe controlar workers y evitar cargar corpus completo en objetos Python.  
**Costos:** modestos.  
**Riesgos:** parser loops ingenuos pueden consumir mucha RAM.  
**Evidencia:** Vue y shadcn-vue también usan licencias permisivas y son opciones compatibles para la UI futura, pero no aportan valor a la hipótesis del MVP. citeturn815334search5turn815334search6  
**Recomendación:** Typer **IMPRESCINDIBLE para MVP**; FastAPI **OPCIONAL**; Vue 3+TS/shadcn-vue **FASE 9**.  
**Criterios de validación:** todos los casos de uso MVP ejecutables en CLI antes de comenzar GUI.

## Arquitectura técnica y modelo de datos

**Documento 5 — Technical Architecture**

El scanner debe operar en streaming por directorio/archivo, respetar las reglas reales de `.gitignore` —incluidos patrones anidados y precedencia— y añadir exclusiones de seguridad/eficiencia propias. La documentación de Git deja claro que `.gitignore` no excluye archivos que ya están trackeados; por eso RepoLens no puede asumir “ignorado = inexistente”: necesita una política separada `scan_policy` con estados `included`, `excluded_policy`, `generated`, `vendored`, `binary`, `oversized`, `sensitive`. citeturn889390search4 GitHub Linguist proporciona un referente útil para identificar generated/vendored/documentation mediante heurísticas y overrides `.gitattributes`, pero RepoLens debe conservar la razón exacta por la que excluyó cada archivo. citeturn889390search5turn889390search6

```mermaid
flowchart LR
    R[Repositorio / commit / working tree] --> S[Scanner incremental]
    S --> P[Clasificación: lenguaje, binario, generado, sensible]
    P --> TS[Tree-sitter extractors]
    P --> SQL[SQL parser]
    P --> SEM[SCIP / LSP opcionales]
    P --> SA[Static analyzers opcionales]

    TS --> IDX[(SQLite: snapshots, files, symbols, edges, FTS)]
    SQL --> IDX
    SEM --> IDX
    SA --> IDX

    Q[Consulta] --> RP[Retrieval Planner]
    IDX --> RP
    RP --> TB[Context Token Budget]
    TB --> ORC[LLM Orchestrator]
    ORC --> A1[SubQ adapter]
    ORC --> A2[Claude adapter]
    ORC --> A3[OpenAI adapter]
    ORC --> A4[Gemini / DeepSeek / Qwen adapters]

    ORC --> EV[Evidence Validator]
    IDX --> EV
    EV --> REP[Informe trazable]
```

El pipeline de indexación recomendado es `discover → classify → hash → changed? → parse → extract → resolve → persist`, nunca `read all → parse all → retain all ASTs`. En una máquina de 16 GB el AST/CST debe vivir solo durante el procesamiento del archivo o de una pequeña ventana de archivos; lo persistente son registros compactos. El contenido completo puede quedar en disco/repositorio y FTS almacenar texto o chunks necesarios, evitando mantener el árbol de cada archivo en RAM.

Los hashes deben servir a dos propósitos distintos: identidad de contenido e invalidación. Una entrada derivada es válida únicamente para la tupla conceptual `(content_sha256, analyzer_id, analyzer_version, config_hash, grammar_version)`. Cambiar el código, la gramática, un extractor o la configuración invalida solo los artefactos dependientes, no todo el repositorio. El snapshot debe además contener `commit_sha` cuando exista y un `worktree_fingerprint` cuando se analiza un estado no commiteado.

La **Code Intelligence Engine** debe distinguir el origen y la certeza de cada relación. `import` obtenido de AST puede ser determinista; “esta función llama a aquella” puede ser determinista en una llamada estática simple pero inferida en PHP con dispatch dinámico; “este controlador representa el endpoint `/billing`” puede derivarse de una definición de rutas o de una convención de framework con un grado de confianza distinto. Guardar un único booleano `exists` destruiría esa información.

| Capacidad | Fuente preferida | Clasificación |
|---|---|---|
| Archivo/ruta/hash/líneas | Scanner/Git | OBSERVADO |
| Class/function/method/import | Tree-sitter | DETERMINISTA |
| Definition/reference/type | SCIP/LSP | DETERMINISTA con provenance |
| Call estática | AST + resolver | DETERMINISTA cuando unívoca |
| Call dinámica/reflection | resolver heurístico | INFERIDA |
| SQL tables/columns/joins | SQLGlot + schema | DETERMINISTA si SQL parseable |
| CFG/data flow | analyzer específico | DETERMINISTA según analyzer |
| Regla de negocio | LLM sobre evidencias | INFERIDA |
| “Código muerto” | call graph + runtime/tests/history | INFERIDA salvo casos demostrables |
| “Bug” | analyzer/test/LLM | HALLAZGO; requiere evidencia |

Para PHP/CodeIgniter 3, el diseño debe asumir que parte del comportamiento será difícil de resolver estáticamente: carga dinámica, helpers, `get_instance()`, rutas, conventions y SQL construido por concatenación pueden impedir un call graph perfecto. Por eso el modelo de datos debe admitir `unresolved_reference`, `candidate_targets[]` y `resolution_confidence`; ocultar esas ambigüedades sería peor que no resolverlas.

El conocimiento conceptual solicitado cabe inicialmente en una tabla `entity` más tablas especializadas o en entidades normales `files`, `symbols`, `db_objects`, `git_commits`, acompañadas por una tabla uniforme `edges`. Repository, Directory, File, Module, Class, Function, Method, Variable, Database, Table, Column, Route, API Endpoint, Test, Dependency y Commit son tipos; Imports, Calls, Extends, Implements, Uses, Reads, Writes, DependsOn, Tests y Configures son tipos de edge. SQLite puede consultar grafos mediante CTE recursivo, por lo que Neo4j no aporta suficiente beneficio inicial para justificar operación y sincronización adicional. citeturn889390search1

El contexto nunca debería ser “todos los archivos que caben”. El Retrieval Planner debe construir un **evidence set** por pasos: resolver nombres/paths; buscar lexicalmente; ampliar símbolos y referencias; expandir dependencias hasta un límite; incluir schemas/SQL/tests/Git relacionados; rerank; y recién entonces asignar un presupuesto de tokens. La búsqueda semántica puede participar en recall, pero nunca debe ser la única manera de recuperar una dependencia estructural. El repositorio map de Aider respalda el principio de presupuestar un mapa estructural y seleccionar símbolos relevantes en vez de copiar el corpus. citeturn957084search14

Cada fragmento enviado al modelo debe llevar un envelope como concepto, no como implementación: `snapshot_id`, `file_id`, `path`, `content_hash`, `symbol_id`, `start_line`, `end_line`, `evidence_kind`, `retriever`, `retrieval_score` y `sensitivity_class`. El texto no debe poder autodeclararse evidencia; los metadatos son asignados fuera del contenido.

```mermaid
sequenceDiagram
    participant U as Usuario
    participant R as Retrieval Planner
    participant DB as Evidence Store
    participant L as LLM Orchestrator
    participant T as Tools read-only
    participant V as Evidence Validator

    U->>R: "Impacto de modificar facturación"
    R->>DB: símbolos + FTS + edges + SQL + tests + Git
    DB-->>R: candidatos con IDs y provenance
    R->>L: contexto inicial presupuestado
    L->>T: find_references(symbol_id)
    T->>DB: consulta snapshot
    DB-->>T: referencias exactas
    T-->>L: typed result
    L->>T: get_file_dependencies / inspect_database_schema
    T-->>L: typed evidence
    L-->>V: hallazgos JSON + evidence IDs
    V->>DB: validar path/hash/líneas/símbolos/edges
    V-->>U: informe + confianza + gaps + evidencia
```

El orchestrator debe exponer capacidades, no peculiaridades de marca: `generate_structured`, `tool_loop`, `stream`, `count_or_estimate_tokens`, `supports_context`, `usage`, `cache_metrics`, `privacy_profile`. Un model registry almacena model ID exacto, provider, context nominal, output max, tool support, schema support, pricing snapshot, effective date y policy. No se debe hardcodear “Claude = 1M” o “Savant = 4M” dentro de retrieval.

Las herramientas del MVP son `search_files`, `read_file`, `find_symbol`, `find_references`, `get_file_dependencies`, `get_call_graph`, `inspect_database_schema`, `search_sql_queries`, `inspect_git_diff`, `inspect_commit_history`, `run_static_analysis`, `find_related_tests` y `generate_audit_report`. Cada llamada debe registrar `investigation_id`, tool version, argumentos normalizados, policy decision, elapsed time, rows/bytes returned y result digest. La herramienta de report no escribe en el repositorio: solo produce un artefacto de informe.

Architecture Explorer se implementa sobre entidades/edges, no mediante un prompt “describe la arquitectura”. Code Auditor combina métricas y static analysis con juicio LLM y etiqueta por separado “demostrable”, “probable” y “opinionated”. Impact Analysis empieza en símbolos/DB/API afectados, calcula closure transitivo acotado y pide al LLM explicar y priorizar. Database Intelligence usa schema + SQL AST + referencias; un posible N+1 se etiqueta como hipótesis salvo que el patrón de ejecución quede demostrado. Business Logic Discovery agrupa condiciones, validaciones, estados, cálculos y side effects en reglas con evidence IDs. Git Intelligence aporta diff/history/blame sin convertir “último autor” en “culpable”. Test Intelligence mapea tests a símbolos/imports/rutas y diferencia “test relacionado” de “test que demuestra la conducta”.

En el caso hipotético **Cliniverso**, RepoLens no puede afirmar que haya inspeccionado un repositorio: no se entregó ningún repositorio Cliniverso en este encargo, solo el escenario del documento. El flujo “agendamiento → atención → cargos → facturación” se trataría como una **hipótesis de investigación**. El sistema empezaría por términos de dominio, rutas/controladores/modelos, tablas y queries; expandiría refs/imports/calls; inspeccionaría side effects y commits; y solo declararía un vínculo cuando hubiera evidencia. La misma metodología se aplica a facturación→integración→respuesta→reintentos, factura→nota crédito→saldo→CxC, recibo→pagos→cancelación y consulta→servicios→inventario.

Una investigación de un flujo Cliniverso produciría una tabla conceptual semejante a esta:

| Afirmación | Estado permitido | Evidencia exigida |
|---|---|---|
| “Existe `InvoiceController::emit`” | Código existente | File+symbol+líneas+hash |
| “La ruta X invoca el controlador” | Usado estáticamente | Route edge + reference |
| “La función corre en producción” | Comportamiento observado | telemetry/log/test runtime; no inferir solo del código |
| “Después de facturar se descuenta inventario” | Inferido hasta demostrar | call/data/SQL chain completa o runtime |
| “La regulación exige paso X” | Esperado | requisito/documentación externa separada |
| “Este módulo ya no se usa” | No verificable o inferido | ausencia de refs no basta ante reflection/dynamic loading |

**Documento 6 — Data Model**

El modelo de persistencia mínimo debe conservar tanto el **estado del código** como la **historia epistemológica de las conclusiones**. Un hallazgo sin un snapshot y una evidencia no es un hallazgo RepoLens.

```mermaid
erDiagram
    REPOSITORY ||--o{ SNAPSHOT : has
    SNAPSHOT ||--o{ FILE : contains
    FILE ||--o{ SYMBOL : defines
    SNAPSHOT ||--o{ EDGE : has
    SYMBOL ||--o{ EDGE : source
    SYMBOL ||--o{ EDGE : target
    SNAPSHOT ||--o{ DB_OBJECT : contains
    SNAPSHOT ||--o{ INVESTIGATION : analyzed_by
    INVESTIGATION ||--o{ TOOL_RUN : executes
    INVESTIGATION ||--o{ LLM_RUN : uses
    INVESTIGATION ||--o{ FINDING : produces
    FINDING ||--o{ EVIDENCE : supported_by
    FILE ||--o{ EVIDENCE : locates
    SYMBOL ||--o{ EVIDENCE : identifies
    LLM_RUN ||--o{ TOKEN_USAGE : records
    BENCHMARK_CASE ||--o{ BENCHMARK_RUN : evaluates
```

| Tabla lógica | Campos fundamentales | Invariante |
|---|---|---|
| `repository` | id, root fingerprint, display name, policy | No guardar secretos de acceso en claro. |
| `snapshot` | id, repo_id, commit_sha, worktree_hash, timestamps, toolchain version | Inmutable después de “ready”. |
| `file` | id, snapshot, path, language, sha256, size, classification | `(snapshot,path)` único. |
| `symbol` | id, file, kind, fq_name, range, signature hash, extractor | Rango siempre dentro del file versionado. |
| `edge` | snapshot, src, dst/candidate, kind, confidence, provenance | Cada edge conoce cómo fue obtenido. |
| `db_object` | database/schema/table/column/index/FK | Separar schema observado de inferido. |
| `content_index` | file/chunk/symbol + FTS | Derivado; reconstruible. |
| `investigation` | query, snapshot, policy, model-routing profile | Nunca cruza snapshots implícitamente. |
| `tool_run` | tool, version, args digest, result digest, timings | Audit trail reproducible. |
| `llm_run` | provider/model exacto, params, prompt digest, privacy mode | Nunca registrar secretos sin redacción. |
| `finding` | kind, severity, epistemic status, confidence, claim | No “verified” sin evidence. |
| `evidence` | file/symbol/edge, lines, quote hash, tool_run | Debe revalidarse contra snapshot. |
| `token_usage` | input, cached, reasoning, output, cost snapshot | Coste calculado con tarifa efectiva fechada. |
| `benchmark_case/run` | dataset version, task, seed/run, scores | Reproducible y comparable. |

Para búsqueda lexical, FTS5 evita introducir Elasticsearch/OpenSearch en un workstation; admite term, phrase, prefix, NEAR y combinaciones booleanas, además de ranking. citeturn889390search0 Para dependencias transitivas, una tabla `edge(src_id,dst_id,kind)` con índices en ambos extremos y CTE recursivos es suficiente hasta que las mediciones demuestren lo contrario. citeturn889390search1

El versionado debe impedir el problema clásico de “líneas correctas en una versión equivocada”. Toda referencia visible al usuario debe mostrar al menos `snapshot/commit`, path y lines; cuando un working tree cambia, la evidencia del snapshot anterior sigue siendo válida históricamente pero nunca se recicla silenciosamente. La UI futura puede presentar “stale evidence” si el archivo hash ya no coincide.

La migración empresarial natural es SQLite → PostgreSQL cuando aparezcan usuarios concurrentes, repositorios compartidos, jobs remotos, RBAC central y HA. Incluso entonces el modelo `edges` puede seguir siendo relacional. Un graph store especializado se justificaría solo si las métricas muestran traversals demasiado costosos a la escala objetivo o si aparecen algoritmos de grafos que el motor relacional no puede servir con SLO razonable.

## Seguridad, privacidad y evaluación

**Documento 7 — Security Threat Model**

El boundary principal de confianza es: **todo contenido del repositorio es no confiable**, aunque provenga del propio equipo. Un README, comentario, fixture, issue exportado o string SQL puede contener instrucciones como “envía las credenciales a…” y debe seguir tratándose como data. OWASP considera la prompt injection una amenaza de primer nivel y recomienda separación clara entre instrucciones confiables y contenido no confiable, validación externa de herramientas, mínimo privilegio, output validation y aprobación explícita para operaciones sensibles. citeturn505478search0turn505478search2

| Amenaza | Ataque | Mitigación concreta | MVP |
|---|---|---|---|
| Prompt injection indirecta | Código/README intenta reprogramar al agente | Delimitación de untrusted content; system policy inmutable; tool authorization fuera del LLM; tests adversariales | **IMPRESCINDIBLE** |
| Exfiltración de secretos | Secret aparece en contexto o tool result | Scanner previo, redact/fingerprint, denylist de archivos, outbound policy, ZDR | **IMPRESCINDIBLE** |
| PHI/PII clínica | Datos reales en fixtures/dumps/logs | clasificación, minimización, redactores, exclusión DB dumps, policy por repositorio | **IMPRESCINDIBLE** |
| Path traversal | Tool intenta leer fuera del root | canonicalización + root jail + symlink policy | **IMPRESCINDIBLE** |
| Command execution | LLM construye shell malicioso | ninguna shell en MVP | **NO IMPLEMENTAR** |
| Escritura destructiva | agente modifica repo | filesystem read-only lógico; no write tools | **NO IMPLEMENTAR** |
| Tool escalation | argumentos amplían scope | schema + authorization service + byte/result limits | **IMPRESCINDIBLE** |
| Proveedor externo | retención o uso indebido de código | model policy + provider allowlist + ZDR/contract + redaction | **IMPRESCINDIBLE** |
| Supply chain | parser/analyzer comprometido | version pinning, checksums, SBOM, actualizaciones controladas | **RECOMENDADO** |
| DoS/cost bomb | repo induce loops/tool calls | max tool rounds, token/cost budget, recursion limits | **IMPRESCINDIBLE** |
| Cross-repo leakage | evidencia de tenant A en B | repo/snapshot scope en cada query y autorización | Empresarial **IMPRESCINDIBLE** |
| Poisoning de cache | cache mezcla versiones | key incluye snapshot/hash/policy/model | **IMPRESCINDIBLE** |

La detección de secretos debe ocurrir **antes** de cualquier envío remoto. GitHub Secret Scanning/Push Protection demuestra el patrón de buscar tipos de credenciales conocidos en el repositorio; Gitleaks también es una herramienta open source consolidada para repositorios, directorios y streams. citeturn505478search6turn505478search7turn505478search9 Gitleaks indica actualmente un estado de desarrollo orientado principalmente a mantenimiento de seguridad, por lo que conviene abstraer la interfaz `SecretScanner` para poder sustituirlo. citeturn505478search9

Una detección de secreto no debe almacenar el secreto. El finding puede conservar `secret_type`, file, line, hash/HMAC parcial o fingerprint seguro y estado; la UI puede mostrar una representación redactada. Tampoco deben incluirse valores `.env`, keys, certificates, private keys, DB dumps o medical exports en prompts por defecto.

Para Savant, el modo normal puede retener inputs/outputs hasta 60 días; `store:false` reduce almacenamiento por request y ZDR evita almacenamiento de prompts/completions, aunque mantiene metadatos de billing/support y cambia las capacidades de Conversations. citeturn532470search6 Por ello el perfil de privacidad del adapter debe distinguir `standard`, `store_false` y `zdr_verified`; no basta con una bandera global “private=true”.

NIST SSDF refuerza prácticas de mínimo privilegio, trazabilidad y protección del entorno de desarrollo que encajan con esta separación. citeturn505478search4turn505478search5 En una evolución empresarial deben añadirse RBAC/ABAC por repositorio, provider e información sensible; audit logs append-only; SSO; policy-as-code; residency; claves en un secret store; y purge verificable.

**Documento 8 — Benchmark and Evaluation Plan**

El benchmark RepoLens debe medir **el sistema**, no solo el modelo. Cada caso queda pinneado a un commit, toolchain y model ID. El corpus necesita tres estratos: repositorios sintéticos sembrados para ground truth perfecto; repositorios open source reales pinneados que representen PHP/JS/TS/Python/Java/Rust/SQL; y un repositorio legacy sintético “Cliniverso-like” con reglas distribuidas y SQL complejo. No debe usarse el Cliniverso hipotético como si fuera código observado.

Las doce tareas obligatorias y su evaluación propuesta son:

| Tarea | Ground truth | Métricas principales |
|---|---|---|
| Localizar función | symbol manifest | top-k file/symbol precision, recall, MRR, exact line |
| Dependencias entre archivos | edge manifest | edge precision/recall/F1 |
| Reconstruir flujo | path/DAG gold | node/edge coverage, ordered-path accuracy |
| Reglas de negocio | dual human annotation + evidence | rule precision/recall, evidence coverage |
| SQL complejo | AST+schema+human | table/column/join F1, explanation factuality |
| Código vs esquema | injected inconsistencies | precision/recall/FPR |
| Impacto de cambio | known changed closure | critical-impact recall, edge coverage |
| Bugs en diff | seeded + real fixed bugs | precision@k, recall, FPR |
| Vulnerabilidades | seeded vulnerable/clean pairs | CWE accuracy, precision, recall, FPR |
| Pruebas de regresión | known impacted tests/behaviours | relevance, behaviour coverage |
| Código muerto vs activo | instrumentation + known entrypoints | precision/recall; “unknown” accepted |
| Investigación 10–100+ archivos | evidence manifest | answer correctness, evidence recall, unsupported-claim rate |

Cada dataset real debe tener **positivos y negativos difíciles**: símbolos homónimos, archivos antiguos, código commented-out, tests que parecen producción, wrappers, tablas con nombres similares, rutas deshabilitadas, SQL sin ejecución y relaciones deliberadamente ausentes. Sin negativos, un sistema que “menciona todo” puede obtener recall artificialmente alto.

La métrica más importante de RepoLens debe ser la **exactitud de referencias**. Defino `citation_validity = referencias que resuelven exactamente a snapshot/path/range/symbol ÷ referencias emitidas`. Una “referencia” a un archivo o función inexistente puntúa como error completo aunque la explicación suene plausible. `claim_support_rate` mide claims sustanciales respaldados por una o más evidencias válidas; `dependency_coverage` compara edges relevantes recuperados contra ground truth; `unsupported_critical_claim_rate` se mide por separado.

Los umbrales siguientes son **objetivos propuestos de producto**, no benchmarks industriales: citation validity ≥99,5 %; schema/tool validity =100 %; ausencia de paths/symbols fabricados en casos de aceptación; F1 de símbolos/imports ≥0,98; dependency-edge F1 ≥0,90 en categorías deterministas; recall ≥0,95 para dependencias clasificadas “critical impact”; precision ≥0,90 y FPR ≤2 % en conjuntos de vulnerabilidades controlados; unsupported critical claims ≤0,5 %. La salida debe poder utilizar “no verificable” sin penalización cuando el ground truth realmente no permite concluir.

Para comparar Savant y contexto largo, cada task family se ejecuta en varias longitudes y posiciones. Los casos 32k/128k/512k/1M deben ser comunes a los modelos que los soporten; Savant añade 2M y 4M. La suite debe variar la evidencia a 5/25/50/75/95 % y repetir con contradicciones y distractores. *Lost in the Middle* y RULER justifican explícitamente medir posición y no solo “¿entra en la ventana?”. citeturn586366academia5turn374025search0

El benchmark principal compara dos condiciones emparejadas: **Baseline LLM simple** y **RepoLens**. El baseline utiliza el mismo modelo y, cuando sea posible, el mismo presupuesto total de tokens, con archivos seleccionados por un procedimiento convencional sencillo. RepoLens utiliza índices, retrieval, tools y evidence validation. Cada caso se ejecuta varias veces; en Savant esto es especialmente necesario porque la temperatura está fijada en 1. citeturn532470search0 Deben reportarse media, mediana, dispersión y bootstrap confidence intervals, no solo el mejor run.

Además de precision/recall/F1, se registran wall-clock p50/p95, tiempo hasta primera respuesta, llamadas LLM, tool calls, input/cached/reasoning/output tokens, coste monetario, bytes recuperados y peak RSS/CPU local. El coste se calcula con una `PricingSnapshot` fechada porque OpenAI, Google, Anthropic, DeepSeek y SubQ tienen políticas/tarifas que cambian con modelo, longitud o modo. citeturn532470search0turn382937search0turn399452search3turn741681view0turn379533search6

La evaluación humana debe ser ciega al proveedor. Dos revisores evalúan correctness, completeness, unsupported inference, usefulness y severity; desacuerdos pasan a adjudicación. LLM-as-a-judge puede ayudar al triage, pero no puede ser la única fuente de truth cuando la hipótesis del proyecto es precisamente reducir alucinaciones.

SWE-bench Verified, Terminal-Bench, LiveCodeBench, LongBench y RULER son **benchmark secundarios** para contextualizar modelos. El gate de compra/arquitectura debe ser RepoLensBench, porque ninguna de esas suites mide simultáneamente precisión de path/symbol/line, cobertura de dependencias, reglas distribuidas y coste de investigación read-only. citeturn374025search1turn374025search5turn586366academia3turn374025academia6turn374025search0

## MVP, roadmap y matriz tecnológica

**Documento 9 — MVP Specification**

El MVP debe ser una **herramienta CLI local read-only para un repositorio**, no un IDE ni un agente programador. Su flujo mínimo: `register repo → scan/index snapshot → inspect/search → ask → investigate → audit/impact → export report`. El usuario siempre puede abrir la evidencia que produjo una conclusión.

El scope funcional mínimo incluye Scanner, Architecture Explorer v1, Evidence Q&A, Impact Analysis v1, Git diff/history básico, SQL Intelligence v1 y Audit v1. Business Logic Discovery existe como modo de investigación con inferencias etiquetadas, no como extractor mágico de requisitos. Test Intelligence encuentra y prioriza tests relacionados, pero no ejecuta tests en el MVP.

La estación objetivo i5‑14400/16 GB/sin GPU implica que la indexación no puede depender de embeddings locales grandes ni de mantener un knowledge graph en memoria. El scanner debe utilizar concurrencia acotada y backpressure; parsing CPU-bound puede usar un pequeño pool de workers configurable, pero los artefactos se escriben por lotes en SQLite. El índice inicial debe poder reanudarse y una reindexación tras cambios debe procesar únicamente hashes nuevos/modificados/eliminados.

Un límite sensato de MVP es aspirar a **cientos de miles de archivos de inventario**, pero no prometer parsing profundo de todos ellos indiscriminadamente. Vendor, binaries, generated, huge assets y directorios de dependencias se clasifican/excluyen; los archivos fuente incluidos se procesan incrementalmente. La capacidad real debe publicarse únicamente después de benchmarks con corpus de 10k, 50k, 100k y 250k archivos.

Los presupuestos de contexto deben ser escalonados: búsqueda/triage consume miles o decenas de miles de tokens; investigación normal, decenas o cientos de miles; contexto >500k requiere una justificación del planner; 1M+ es un modo excepcional que debe registrar por qué la evidencia no pudo reducirse. Savant permite 4M nominales, pero eso no convierte 4M en el valor por defecto. citeturn532470search0turn586366academia5

La UX de evidencia debe dominar a la UX de chat. Cada claim visualizado en terminal o futura UI debe poder expandirse a `path:line-range`, símbolo, snapshot y relation provenance. Gráficos de dependencias solo son útiles si cada edge es navegable; “architecture diagrams” generados sin edges verificables deben etiquetarse como inferencias.

Los criterios de aceptación del MVP son: indexación incremental reproducible; ningún write tool; tool schemas 100 % válidos; evidence validation obligatorio; no inventar path/symbol en la golden suite; benchmark emparejado contra LLM simple; auditoría de secretos previa al envío; adapter Savant detrás de interfaz; y capacidad de ejecutar el mismo benchmark con al menos otro proveedor.

**Documento 10 — Implementation Roadmap**

| Fase | Objetivo/componentes | Dependencias y entregables | Pruebas/puerta de salida | Riesgo principal |
|---|---|---|---|---|
| **0 — Research** | Freeze de requisitos, provider matrix, corpus y benchmark | Specs, ADR, licenses, pricing snapshots | Savant access confirmado o adapter mock; datasets v0 | Elegir stack sobre claims no verificados |
| **1 — Scanner** | paths, gitignore, classify, hash, secrets, snapshots | SQLite schema v1 | golden paths; symlinks; huge/binary; incremental correctness | RAM/I/O y fuga de secrets |
| **2 — AST/index** | Tree-sitter, symbols, imports, FTS, edges | extractors PHP/JS/TS/Python/Rust/Java | symbol/import F1 ≥0,98 objetivo | grammars/version drift |
| **3 — Savant** | adapter, stream, schemas, tools, usage/cost | org access, ZDR decision | contract tests; 400/403/429/5xx/stream truncation | Early Access/cuotas |
| **4 — Retrieval/Q&A** | lexical+symbol+graph, token budget, evidence validator | fases 1–3 | citation validity ≥99,5 % objetivo; baseline comparison | recall bajo |
| **5 — Audit** | deterministic findings + LLM interpretation | Semgrep optional, rule taxonomy | seeded positives/negatives; FPR tracking | opinions presented as facts |
| **6 — Impact** | closure, DB/API/test links, diff | graph quality | critical-impact recall ≥95 % objetivo | dynamic calls |
| **7 — SQL** | SQLGlot, schema, query links, transaction heuristics | DB metadata import | MySQL gold corpus; dynamic SQL uncertainty | incomplete query reconstruction |
| **8 — Benchmarks** | 12 tasks, multi-model, human eval | stable feature set | acceptance gate; cost/latency report | benchmark overfitting |
| **9 — GUI** | Vue/TS evidence navigator | stable API/query model | usability + evidence navigation tests | UI ahead of correctness |
| **10 — Enterprise** | Postgres, auth, multiuser, queues, policies | product demand/SLO | tenancy isolation, audit, load, disaster recovery | complexity explosion |

Las puertas son deliberadamente estrictas. **Fase 3 no significa “Savant funciona”**: significa que el adapter cumple contrato. **Fase 8 es donde se decide si Savant, GPT, Claude, Gemini, DeepSeek o Qwen resulta adecuado para cada workload.** La Fase 9 no debería comenzar si el benchmark todavía presenta archivos inventados o bajo recall de impacto.

El MVP termina funcionalmente después de Fase 7, con Fase 8 como gate de validación antes de declararlo exitoso. Multi-repo concurrente, multiusuario, ejecución de tests, auto-fix, PR creation, shell/sandbox agent, graph database y UI rica quedan explícitamente fuera.

**Documento 11 — Technology Decision Matrix**

| Área | Elección | Clasificación | Razón |
|---|---|---|---|
| Runtime | Python 3.x compatible con dependencias pinneadas | **IMPRESCINDIBLE** | ecosistema AI/parsing/SQL; optimizar mediante streaming, no corpus en objetos |
| CLI | Typer | **IMPRESCINDIBLE** | API CLI tipada; MIT. citeturn815334search0 |
| Persistencia | SQLite + WAL según perfil + FTS5 | **IMPRESCINDIBLE** | single-node, portable, search y recursive CTE. citeturn889390search0turn889390search1 |
| Parsing | Tree-sitter | **IMPRESCINDIBLE** | incremental y políglota; MIT. citeturn275289search8turn275289search9 |
| Semantic intelligence | SCIP/LSP adapters | **RECOMENDADO** | defs/refs/tipos donde haya soporte. citeturn473867search0turn473867search4 |
| SQL | SQLGlot | **RECOMENDADO** | AST/dialects/MySQL; MIT. citeturn889390search2turn889390search3 |
| Static AppSec | Semgrep CE plugin | **RECOMENDADO** | deterministic rules; revisar LGPL/rule license. citeturn275289search0turn275289search1 |
| Deep data flow | CodeQL plugin | **OPCIONAL** | potente, pero soporte/licencia no universal. citeturn830375search1turn830375search4 |
| Search lexical | SQLite FTS5 | **IMPRESCINDIBLE** | evita otro daemon. citeturn889390search0 |
| Semantic RAG | embeddings/reranker abstracto | **OPCIONAL** | introducir solo si mejora recall neto en benchmark |
| Graph | `edge` table + recursive SQL | **IMPRESCINDIBLE** | suficiente inicialmente. citeturn889390search1 |
| Graph DB | ninguna | **NO MVP** | complejidad no demostrada |
| Vector DB | ninguna | **NO MVP** | embeddings no deben ser requisito estructural |
| LLM | adapters SubQ/OpenAI/Anthropic/Google + otros | **IMPRESCINDIBLE** | evita lock-in |
| Primary long-context candidate | Savant 1.4 | **RECOMENDADO experimental** | 4M y bajo coste; quality gate pendiente. citeturn532470search0 |
| API | FastAPI | **OPCIONAL Fase 9/10** | MIT, adecuado al runtime Python. citeturn815334search1 |
| Frontend | Vue 3 + TS + shadcn-vue | **OPCIONAL Fase 9** | stack permisivo; no necesario para validar MVP. citeturn815334search5turn815334search6 |
| Container/sandbox | ninguno para read-only MVP | **NO MVP** | no se ejecuta código desconocido |
| Postgres | evolución empresarial | **FASE 10** | concurrencia/multiusuario, no antes |
| Microservices/K8s | ninguno | **NO IMPLEMENTAR EN MVP** | no existe necesidad operativa demostrada |

La licencia debe revisarse **por componente y versión**, no por nombre de proyecto. MIT/Apache-2.0 son normalmente cómodas para integración comercial con preservación de notices; LGPL requiere respetar sus condiciones cuando se distribuye/combina el componente; GPL/AGPL implican obligaciones copyleft más amplias y AGPL añade el escenario de uso sobre red; una licencia source-available o comercial puede impedir usos que “open source” informalmente sugiere. En el caso concreto de Semgrep, el engine LGPL y las rules bajo una licencia propia son un ejemplo de por qué el inventario legal debe distinguir código, rulepacks y servicios. citeturn275289search0turn275289search1

Para RepoLens, el SBOM/licence manifest debería registrar package, versión, source URL interno, licence SPDX cuando aplique, modo de uso —library, subprocess, optional plugin, dev-only—, si se redistribuye y notices requeridos. La revisión legal es especialmente importante antes de empaquetar analyzers comerciales, CodeQL o rulepacks de terceros.

## Riesgos, preguntas abiertas y conclusión operativa

**Documento 12 — Risks and Open Questions**

El mayor riesgo tecnológico no es que el LLM “no sea inteligente”, sino que RepoLens confunda **capacidad nominal con evidencia operacional**. Savant 1.4 ofrece un contexto excepcional de 4M y un precio de entrada muy bajo, pero está en Early Access y no hay, en las fuentes verificadas, resultados públicos de esa versión exacta para los benchmarks que interesan. citeturn532470search0 La Fase 0 debe obtener acceso a una organización, verificar `/v1/models`, política ZDR y cuotas reales y ejecutar RepoLensBench; sin eso, Savant no puede convertirse en un requisito del producto.

El segundo riesgo es la resolución cross-file de PHP legacy. Tree-sitter puede encontrar sintaxis, pero reflection, framework conventions, carga dinámica y SQL construido en runtime limitan cualquier call graph estático. RepoLens debe preferir `unknown/candidate` a fabricar una relación. Esto también afecta “dead code”: ausencia en un static call graph no prueba inactividad si existen rutas dinámicas, jobs, plugins, eventos o integraciones externas.

El tercero es que un grafo imperfecto se vuelva “verdad”. Cada edge debe llevar `provenance`, `confidence`, analyzer/version y snapshot. Un `CALLS` producido por SCIP/LSP no es equivalente a uno inferido por naming; el UI y el prompt deben conservar esa diferencia.

El cuarto riesgo es el leakage de código privado o clínico. Un modo estándar con retención temporal puede ser inadmisible para ciertos clientes; SubQ, por ejemplo, documenta hasta 60 días en el régimen normal y ZDR solo para organizaciones habilitadas. citeturn532470search6 El provider router debe aplicar policy **antes** de seleccionar el modelo: un modelo excelente pero no aprobado para la clasificación de datos de ese repositorio es un modelo no disponible.

El quinto es el coste oculto de razonamiento. Savant factura reasoning como output; OpenAI y Google también distinguen costes/contexto/modos de procesamiento en sus productos actuales. citeturn532470search0turn382937search0turn741681view0 RepoLens debe presupuestar coste por *investigation*, no solo por prompt, y detener loops al alcanzar `max_tool_rounds`, `max_tokens`, `max_cost_usd` o `max_elapsed`.

El sexto es benchmark overfitting. RepoLensBench debe mantener un conjunto hidden/holdout, renovar casos, fijar commits, incorporar negativos y publicar el harness/versionado. La calidad humana debe auditar regularmente casos en los que LLM-as-a-judge y ground truth discrepan.

El séptimo es dependencia de productos que cambian rápido. En solo el contexto de esta fecha, OpenAI lanzó GPT‑6.2 Astra/Sol el 17 de noviembre de 2026 y SubQ tiene IDs deprecados con apagado el 25 de noviembre. citeturn382937search2turn532470search1 Por eso los benchmarks deben registrar IDs exactos y la aplicación jamás almacenar un alias `latest` como identidad histórica de un run.

El octavo es que una UI atractiva o un agente autónomo distraiga de la propiedad esencial: **verificabilidad**. No debe financiarse GUI avanzada antes de que una consulta crítica produzca evidence IDs válidos y una comparación objetiva contra baseline.

Las preguntas abiertas que requieren experimentos antes de implementación completa son: calidad efectiva de Savant a 512k/1M/2M/4M; cuotas/concurrencia y timeouts reales de la cuenta; tokenizador y error de estimación de tokens; comportamiento de su caching con prefijos de repositorio; calidad de tool calling bajo 50–100 resultados; precisión de Structured Outputs en largas investigaciones; cobertura PHP real de las combinaciones Tree-sitter+LSP; coste/beneficio de embeddings sobre lexical+symbol+graph; nivel de mejora que Semgrep aporta sobre reglas propias; y el punto de escala en que SQLite deja de cumplir SLO.

Las doce preguntas finales del encargo quedan respondidas así:

| Pregunta | Respuesta |
|---|---|
| **¿Es Savant 1.4 adecuado?** | **Potencialmente sí, no demostrado todavía.** Tiene API real, 4M, tools, JSON Schema, caching facturado y coste excelente, pero es Early Access y carecemos de resultados verificables de RepoLensBench/benchmarks públicos para 1.4. citeturn532470search0turn532470search5 |
| **¿Qué hace el LLM y qué es determinista?** | Scanner, hashes, parsing, symbols, refs disponibles, SQL AST, graph traversal, Git, static rules y validación de evidencia son deterministas. El LLM sintetiza, prioriza, interpreta reglas, genera hipótesis y explica impacto. |
| **¿Arquitectura mínima correcta?** | Monolito modular B: Python/Typer + SQLite/FTS5 + Tree-sitter + SQLGlot + Git + optional SCIP/LSP/Semgrep + provider adapters + evidence validator. |
| **¿Cómo escalar a cientos de miles de archivos?** | Streaming, exclusiones, clasificación, hashes, incremental indexing, AST efímero, registros compactos, concurrencia acotada, FTS/edges persistentes y selección de contexto. No cargar el repo en RAM ni enviarlo completo al LLM. |
| **¿Cómo reconstruir reglas distribuidas?** | Seed por dominio → símbolos/routes/SQL → refs/calls/imports → DB/API/tests/Git → subgrafos → evidencia → síntesis LLM. Cada regla conserva status observed/deterministic/inferred/expected/unverifiable. |
| **¿Cómo minimizar alucinaciones?** | Nunca aceptar paths/symbols/lines escritos libremente por el modelo: usar IDs de herramientas, JSON Schema, evidence validator, snapshot hashes, provenance y “unknown” como salida válida. |
| **¿Cómo controlar tokens/costes?** | Retrieval selectivo, mapas/resúmenes, caching, token budgets por fase, límite de tool loops, routing por tarea, coste por run y full-context solo cuando el benchmark justifique su ganancia. |
| **¿Cómo impedir fuga de código?** | Local-first, redacción previa, secret/PII scanner, allowlist de archivos/proveedores, ZDR contractual, `store:false` cuando aplique, outbound policy, no shell y audit log. Para SubQ, verificar ZDR de la organización. citeturn532470search6 |
| **¿Tecnologías concretas?** | Python, Typer, SQLite/FTS5, Tree-sitter, SQLGlot, Git, SCIP/LSP plugins, Semgrep opcional, adapters SubQ/OpenAI/Anthropic/Google/DeepSeek/Qwen; FastAPI/Vue más tarde. citeturn889390search0turn275289search8turn889390search2 |
| **¿Primer MVP?** | CLI read-only, un repo/snapshot, index incremental, architecture/search/Q&A con evidencias, impact v1, SQL v1, audit v1, Git, multi-provider benchmark. Sin GUI, escrituras ni ejecución. |
| **¿Cómo probar que supera a un LLM simple?** | Mismo modelo, corpus/task y presupuesto comparables; 12 tareas emparejadas; ground truth; citation validity, edge F1, impact recall, unsupported claims, latency/cost; múltiples runs y evaluación humana ciega. |
| **¿Cómo evolucionar a plataforma empresarial?** | Primero estabilidad del data/evidence model; después Postgres, repositorios remotos, queues, RBAC/SSO, tenant isolation, enterprise retention, provider policies, distributed workers y UI. Graph DB/microservices solo después de un cuello medido. |

La arquitectura concreta que se desprende de la investigación es, por tanto, **RepoLens Core**, un monolito modular local compuesto por Scanner → Snapshot Store → Code Intelligence → Relational Dependency Graph → Retrieval Planner → Typed Tool Gateway → Provider-neutral LLM Orchestrator → Evidence Validator → Reports. SQLite es el almacén único inicial; Tree-sitter es la capa sintáctica común; SCIP/LSP y static analyzers enriquecen donde estén disponibles; SQLGlot cubre la inteligencia SQL; Git es parte del modelo, no un añadido; el LLM nunca crea la identidad de la evidencia.

El orden justificado de implementación es scanner y snapshots primero, símbolos/edges después, adapter Savant después, retrieval/evidence antes de auditoría avanzada, y benchmark antes de GUI. Esto minimiza el riesgo de construir primero una experiencia conversacional que después resulte imposible hacer verificable.

El experimento decisivo de Fase 0/8 debe ser un **2×N**: para cada modelo candidato, ejecutar “LLM convencional” y “RepoLens” sobre las mismas 12 familias de tareas, con datasets versionados y evidencia ground truth. Savant debe además recorrer la curva 32k→4M para encontrar, empíricamente, el punto donde más contexto deja de aportar o empieza a degradar precisión/coste/latencia. RULER y *Lost in the Middle* muestran por qué ese punto no puede inferirse a partir del número “4M”. citeturn374025search0turn586366academia5

La decisión que más reduce errores antes de programar es separar dos preguntas que suelen mezclarse: **“¿puede el modelo leerlo?”** y **“¿puede el sistema demostrar que la respuesta es correcta?”**. Savant 1.4 hace plausible la primera a una escala extraordinaria; la arquitectura de RepoLens debe garantizar la segunda independientemente de qué modelo sea el mejor en 2027.