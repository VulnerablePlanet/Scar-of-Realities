# Prompts de vídeo para Player — listos para Gemini

Biblioteca de referencias de movimiento del personaje principal. **No son animaciones esqueléticas finales**: son material de referencia para mocap y retargeting en Unreal Engine.

## Imagen de referencia (identidad)

- Archivo: `AI_References/Characters/Player/identity/Player_reference_sprint_flow.jpg`
- Ruta absoluta: `F:\projects\Scar of Realities\AI_References\Characters\Player\identity\Player_reference_sprint_flow.jpg`
- Tamaño: 2720×1530 (16:9), JPEG. Es la imagen generada en Flow del personaje Player (alienígena humanoide gris, estilo Crash Bandicoot de PS2).

Adjunta esta imagen como **referencia de identidad** en cada generación. El prompt ya pide mantener exactamente el mismo personaje que la imagen de referencia.

## Cómo usarlos en Gemini

1. Elige generación de **vídeo** (Veo) con formato **16:9** y duración **8 segundos** (o la más cercana que permita el modelo).
2. Adjunta la imagen de referencia anterior como imagen/ingrediente de referencia.
3. Copia un prompt completo y pégalo tal cual (están en inglés porque los modelos de vídeo siguen mejor las instrucciones en inglés).
4. Si la interfaz tiene campo de *negative prompt*, usa el sugerido abajo.
5. Genera cada variación por separado: son tomas independientes, no encadenes una con el final de otra.

**Negative prompt sugerido:**

```text
subtitles, captions, text, letters, logos, watermark, camera cuts, cutaway, camera movement, zoom, pan, handheld shake, cropped body, head cut off, extra characters, background changes
```

**Descripción del personaje** (por si necesitas reforzar la identidad al inicio de un prompt):

```text
Player, a scrappy gray humanoid alien mascot in the style of a PS2-era 3D platformer hero. Oversized rounded head with a tall forehead, two huge glossy black almond-shaped eyes with bright white catchlights, a tiny flat nose and a wide cheeky grin with small pointed teeth. Two thin antennae with glowing magenta tips curve back from the top of the head. Smooth slate-gray skin with a cool lavender sheen. Short slim torso, long thin arms with oversized three-fingered hands, short legs and big rounded feet. He wears a tattered neon-purple vest with a teal collar and a small glowing rainbow crystal pendant. Bold dark ink outlines, chunky cartoon proportions, exaggerated silhouette, expressive and energetic pose. Vibrant psychedelic cosmic palette: magenta, cyan, orange and lime over deep purple space swirls. Painterly hand-drawn textures, flat cel shading, thick ink contours.
```

## Índice de las 14 tomas

| Carpeta | Acción | Variación | Archivo |
|---|---|---|---|
| `locomotion` | Caminar | `walk_v1` — Paso natural continuo | `locomotion/walk_v1.mp4` |
| `locomotion` | Caminar | `walk_v2` — Paso decidido con arranque y frenado | `locomotion/walk_v2.mp4` |
| `locomotion` | Correr | `run_v1` — Carrera constante con arranque y frenada | `locomotion/run_v1.mp4` |
| `locomotion` | Correr | `run_v2` — Arranque explosivo, sprint y frenada en seco | `locomotion/run_v2.mp4` |
| `jumping` | Saltar y aterrizar | `jump_land_v1` — Salto vertical en el sitio con aterrizaje | `jumping/jump_land_v1.mp4` |
| `jumping` | Saltar y aterrizar | `jump_land_v2` — Salto horizontal en carrera con aterrizaje | `jumping/jump_land_v2.mp4` |
| `falling` | Perder el equilibrio y caer | `fall_v1` — Tropiezo y caída hacia delante | `falling/fall_v1.mp4` |
| `falling` | Perder el equilibrio y caer | `fall_v2` — Resbalón y caída hacia atrás con recuperación | `falling/fall_v2.mp4` |
| `impacts` | Recibir un golpe y reaccionar | `hit_v1` — Golpe directo al torso con retroceso | `impacts/hit_v1.mp4` |
| `impacts` | Recibir un golpe y reaccionar | `hit_v2` — Gancho a la cabeza con giro y tambaleo | `impacts/hit_v2.mp4` |
| `dodging` | Rodar y recuperarse | `roll_v1` — Rodada hacia delante desde posición estática | `dodging/roll_v1.mp4` |
| `dodging` | Rodar y recuperarse | `roll_v2` — Rodada desde carrera y salida en marcha | `dodging/roll_v2.mp4` |
| `dodging` | Esquivar un ataque | `dodge_v1` — Salto hacia atrás para esquivar un golpe recto | `dodging/dodge_v1.mp4` |
| `dodging` | Esquivar un ataque | `dodge_v2` — Agacharse y esquivar un golpe a la cabeza | `dodging/dodge_v2.mp4` |

## Prompts

### Caminar (`walk`) — carpeta `locomotion`

#### `walk_v1` — Paso natural continuo

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's line of travel, so the character is always seen in a clean flat side profile, facing right. The full body is visible from head to toe in every frame, with clear margin above the head and below the feet. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience with soft footsteps and breathing. Action: the character walks at a calm, natural pace from the left third of the frame to the right third. Timeline: 0.0-1.0 s: the character stands relaxed in profile at the left third of the frame, arms resting at the sides, weight even on both feet. 1.0-7.0 s: the character walks with six steady, natural steps toward the right, staying fully inside the frame: the leading heel touches the ground first, the foot rolls flat, the weight shifts smoothly over the supporting leg, the back foot pushes off with the toes, the opposite arm swings forward while the hips and shoulders counter-rotate gently, and the head stays level with the gaze forward. 7.0-8.0 s: the character slows and comes to a relaxed stop near the right third of the frame with the feet together.
```

#### `walk_v2` — Paso decidido con arranque y frenado

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's line of travel, so the character is always seen in a clean flat side profile, facing right. The full body is visible from head to toe in every frame, with clear margin above the head and below the feet. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience with soft footsteps and breathing. Action: the character takes a deliberate, brisker walk with a clear start and a clear stop, from the left third of the frame to the right third. Timeline: 0.0-0.8 s: the character stands relaxed in profile at the left third of the frame. 0.8-1.6 s: the character leans slightly forward from the ankles and takes the first step. 1.6-6.8 s: the character walks with purpose and longer steps toward the right: clear heel strikes, strong push-off from the toes of the back foot, arms bent and swinging opposite to the legs, shoulders level and head steady. 6.8-8.0 s: plants the last foot, straightens the torso and settles into a relaxed stand near the right third of the frame.
```

### Correr (`run`) — carpeta `locomotion`

#### `run_v1` — Carrera constante con arranque y frenada

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's line of travel, so the character is always seen in a clean flat side profile, facing right. The full body is visible from head to toe in every frame, with clear margin above the head and below the feet. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience with soft footsteps and breathing. Action: the character accelerates into a steady run from the left third of the frame and stops at the right third. Timeline: 0.0-0.8 s: the character stands in profile at the left third of the frame in a ready stance, knees slightly bent, arms relaxed. 0.8-1.6 s: two quick accelerating steps forward. 1.6-6.4 s: the character runs at a steady athletic pace toward the right with four full strides: the torso leans slightly forward, the knees drive forward and up, the arms are bent at about ninety degrees and swing in alternation with the legs, each foot lands under the body's center of mass, and there is a clear flight phase between strides when both feet are off the ground. 6.4-8.0 s: two shorter steps to decelerate and a stable standing position near the right third of the frame. The feet never slide on the ground.
```

#### `run_v2` — Arranque explosivo, sprint y frenada en seco

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's line of travel, so the character is always seen in a clean flat side profile, facing right. The full body is visible from head to toe in every frame, with clear margin above the head and below the feet. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience with soft footsteps, a sharp breath and a skid. Action: an explosive start, three sprint strides and a hard braking stop. Timeline: 0.0-0.6 s: the character stands in profile at the left third of the frame. 0.6-1.4 s: the character leans forward and pushes off into a quick sprint start. 1.4-5.6 s: three powerful sprint strides toward the right: strong forward lean, high knee drive, elbows bent and pumping, feet striking under the hips, a long flight phase between strides. 5.6-7.0 s: the character brakes by planting the front foot, hips drop, arms open outward for balance, the torso tilts slightly back. 7.0-8.0 s: recovers to an upright relaxed stand near the right third of the frame.
```

### Saltar y aterrizar (`jump_land`) — carpeta `jumping`

#### `jump_land_v1` — Salto vertical en el sitio con aterrizaje

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's plane of motion, so the character is always seen in a clean flat side profile, facing right. The camera frames the full body from head to toe with extra headroom above the head and margin below the feet, so the whole body stays visible even at the highest point of the jump. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience, a soft foot scuff and the sound of the landing. Action: a vertical jump in place with anticipation, takeoff, apex, landing and recovery. Timeline: 0.0-1.2 s: the character stands in profile in the center of the frame, feet shoulder-width apart, arms relaxed. 1.2-2.1 s: anticipation crouch: hips drop, knees bend, torso leans forward, both arms swing back behind the body. 2.1-2.7 s: jumps straight up off both feet, legs extend fully, arms swing forward and up. 2.7-3.5 s: airborne at the apex: knees tuck slightly, arms raised for balance. 3.5-4.2 s: descends with the legs extending down and the feet reaching for the floor. 4.2-4.9 s: lands on both feet, toes first then heels, knees bend deeply to absorb the impact, hips drop, torso leans forward, arms come forward for balance. 4.9-8.0 s: slowly extends back to an upright relaxed stand in the center of the frame.
```

#### `jump_land_v2` — Salto horizontal en carrera con aterrizaje

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's plane of motion, so the character is always seen in a clean flat side profile, facing right. The camera frames the full body from head to toe with extra headroom above the head and margin below the feet, so the whole body stays visible while airborne. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience, running footsteps and the impact of the landing. Action: a running leap forward with a two-footed landing and recovery. Timeline: 0.0-0.6 s: the character stands in profile at the left third of the frame. 0.6-1.6 s: two quick running strides toward the right. 1.6-2.0 s: takes off from one foot, pushing forward and up. 2.0-3.0 s: flies forward through the air in profile: the front knee drives up, the back leg trails behind, both arms reach forward for balance. 3.0-3.8 s: lands on both feet, the front foot first then the back, knees bend deeply to absorb, hips drop, torso leans forward, arms come out to the sides for balance. 3.8-5.2 s: steadies the stance and stands upright. 5.2-8.0 s: stands relaxed in profile, breathing, in the right half of the frame.
```

### Perder el equilibrio y caer (`lose_balance`) — carpeta `falling`

#### `fall_v1` — Tropiezo y caída hacia delante

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's plane of motion, so the character is always seen in a clean flat side profile, facing right. The camera frames the full body from head to toe and includes the floor, so the whole body stays visible even lying down. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the body. Sounds: quiet studio ambience, stumbling footsteps, a soft impact with the floor and heavy breathing. Action: the character trips and falls forward, then stays on hands and knees. Timeline: 0.0-1.4 s: the character walks two steps toward the right, then the leading foot catches on the floor and stops. 1.4-2.6 s: the body pitches forward over the caught foot, the arms swing outward and forward trying to regain balance, the back leg lifts behind, the torso tips past the point of no return. 2.6-3.8 s: falls forward toward the floor: knees bend, hands reach down in front. 3.8-4.8 s: lands on the floor, hands first and then knees, hips drop, head stays lifted. 4.8-8.0 s: stays on hands and knees on the floor, breathing, looking forward.
```

#### `fall_v2` — Resbalón y caída hacia atrás con recuperación

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's plane of motion, so the character is always seen in a clean flat side profile, facing right. The camera frames the full body from head to toe and includes the floor, so the whole body stays visible even sitting or lying down. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the body. Sounds: quiet studio ambience, a slip, a soft thud on the floor and breathing. Action: the character slips, falls backward onto the floor and gets back up. Timeline: 0.0-1.5 s: the character stands in profile in the center of the frame, steps forward with the right foot and shifts the weight onto it. 1.5-2.4 s: the front foot slips forward on the floor, the torso leans back, the hips drop, both arms windmill outward. 2.4-3.6 s: lands sitting on the floor, hips first, hands catching the floor behind, feet in front. 3.6-5.2 s: rocks to one side, plants a hand and rolls onto the knees. 5.2-8.0 s: pushes up from the knees and returns to an upright stand in the center of the frame.
```

### Recibir un golpe y reaccionar (`hit_react`) — carpeta `impacts`

#### `hit_v1` — Golpe directo al torso con retroceso

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the characters' plane of action, so both figures are always seen in a clean flat side profile. The full body of the main character is visible from head to toe in every frame, with clear margin above the head and below the feet. The main character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience, a dull body impact, a sharp breath and stumbling steps. Action: a plain featureless dark-grey training mannequin delivers one straight punch to the main character's upper chest; the main character absorbs it, stumbles back and recovers. Timeline: 0.0-1.2 s: the main character stands in profile in a relaxed fighting stance facing right, hands near the chest; the plain featureless dark-grey training mannequin stands at the right edge of the frame. 1.2-1.7 s: the mannequin steps in and throws one straight punch that lands on the main character's upper chest. 1.7-2.8 s: the impact: the chest caves in, the shoulders hunch, the head dips, the torso folds forward, and the main character stumbles one step backward to the left with the arms flailing slightly. 2.8-5.0 s: the main character regains balance, straightens up and brings one hand to the chest. 5.0-8.0 s: returns to a stable standing position facing right, breathing deeply.
```

#### `hit_v2` — Gancho a la cabeza con giro y tambaleo

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the characters' plane of action, so both figures are always seen in a clean flat side profile. The full body of the main character is visible from head to toe in every frame, with clear margin above the head and below the feet. The main character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience, a heavy impact, a gasp and staggering footsteps. Action: a plain featureless dark-grey training mannequin throws a heavy hook toward the main character's head; the main character is spun around, staggers backward and recovers the guard. Timeline: 0.0-1.0 s: the main character stands in profile in a guarded fighting stance facing right, forearms raised; the plain featureless dark-grey training mannequin stands at the right edge of the frame. 1.0-1.5 s: the mannequin throws a heavy hook toward the main character's head. 1.5-3.4 s: the hit turns the main character's head and shoulders away to the left, the knees buckle, the torso twists back, and the main character takes two staggering steps backward to the left with the arms loose. 3.4-5.2 s: the main character plants both feet, lowers the hips and steadies the body. 5.2-8.0 s: straightens up and raises the guard again, facing right.
```

### Rodar y recuperarse (`roll_recover`) — carpeta `dodging`

#### `roll_v1` — Rodada hacia delante desde posición estática

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's plane of motion, so the character is always seen in a clean flat side profile, facing right. The camera frames the full body from head to toe and includes the floor, so the whole body stays visible throughout the roll. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the body. Sounds: quiet studio ambience, cloth rustling on the floor and a soft exhale. Action: the character performs one forward shoulder roll and recovers to standing. Timeline: 0.0-1.0 s: the character stands in profile in the center of the frame facing right, relaxed. 1.0-1.7 s: drops into a crouch: knees bend, chin tucks, elbows pull in. 1.7-3.6 s: performs one forward shoulder roll along the floor toward the right: the shoulder leads, the back rounds, the body rotates over the shoulder and across the back, the hips pass over the head, the legs come over the top. 3.6-4.6 s: comes up onto both feet in a low crouch. 4.6-6.2 s: rises to a balanced standing position facing right. 6.2-8.0 s: holds a relaxed ready stance.
```

#### `roll_v2` — Rodada desde carrera y salida en marcha

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the character's plane of motion, so the character is always seen in a clean flat side profile, facing right. The camera frames the full body from head to toe and includes the floor, so the whole body stays visible throughout the roll. The character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the body. Sounds: quiet studio ambience, quick footsteps, cloth rustling on the floor and a sharp exhale. Action: the character runs two steps, dives into a forward shoulder roll and comes up into motion. Timeline: 0.0-0.8 s: the character stands in profile at the left third of the frame facing right. 0.8-1.8 s: takes two quick running steps toward the right. 1.8-3.8 s: dives forward into a shoulder roll: the hands reach the floor, the shoulder leads, the back rounds, the hips pass over the head, the legs swing over. 3.8-4.8 s: comes up onto both feet in a low crouch. 4.8-6.0 s: rises into a running stance. 6.0-8.0 s: takes two quick steps and settles into a stable standing position near the right third of the frame.
```

### Esquivar un ataque (`dodge_attack`) — carpeta `dodging`

#### `dodge_v1` — Salto hacia atrás para esquivar un golpe recto

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the characters' plane of action, so both figures are always seen in a clean flat side profile. The full body of the main character is visible from head to toe in every frame, with clear margin above the head and below the feet. The main character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience, a whoosh of air, a soft landing and breathing. Action: a plain featureless dark-grey training mannequin lunges with a straight punch; the main character hops backward out of reach and returns to guard. Timeline: 0.0-1.0 s: the main character stands in profile in a light fighting stance facing right in the center of the frame, knees softly bent; the plain featureless dark-grey training mannequin stands at the right edge of the frame. 1.0-1.6 s: the mannequin lunges forward with a straight punch aimed at the main character's chest. 1.6-2.2 s: the main character springs backward with a quick hop, bending the knees and pulling the torso back, so the punch passes just in front of the chest without touching. 2.2-3.2 s: lands on both feet with the knees bent, arms out for balance. 3.2-5.0 s: rises to a guarded ready stance facing right. 5.0-8.0 s: holds the stance, breathing quietly.
```

#### `dodge_v2` — Agacharse y esquivar un golpe a la cabeza

```text
SIDE-VIEW MOVEMENT REFERENCE, full body. One continuous unbroken shot with a completely fixed, locked-off camera at eye level, exactly perpendicular to the characters' plane of action, so both figures are always seen in a clean flat side profile. The full body of the main character is visible from head to toe in every frame, with clear margin above the head and below the feet. The main character is exactly the same character as the reference image: same face, hair, outfit, colors, proportions and rendering style in every frame. Minimal studio setting: flat matte neutral floor, plain seamless single-color backdrop, identical from the first to the last frame. Soft even studio lighting, gentle contact shadow under the feet. Sounds: quiet studio ambience, a quick whoosh of air and steady breathing. Action: a plain featureless dark-grey training mannequin throws a fast straight punch toward the main character's head; the main character ducks under it and returns to guard. Timeline: 0.0-1.0 s: the main character stands in profile in a fighting stance facing right, hands up in guard; the plain featureless dark-grey training mannequin stands at the right edge of the frame. 1.0-1.5 s: the mannequin throws a fast straight punch toward the main character's head. 1.5-2.1 s: the main character slips the punch by bending the knees and ducking the head and shoulders down and forward, so the punch passes over the back of the shoulders without touching. 2.1-3.2 s: the main character comes back up, shifting weight onto the back foot. 3.2-5.0 s: returns to the guarded stance facing right. 5.0-8.0 s: holds the stance, breathing quietly.
```
