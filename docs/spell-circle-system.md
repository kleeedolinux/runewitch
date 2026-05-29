# Runewitch Spell Circle System

This document explains the symbolic model behind Runewitch and how that model is converted into the actual recognition, graph, fusion, anomaly, and rendering algorithms in the Bevy implementation. It is intentionally written as a design and engineering document rather than a short feature note. The goal is to preserve the reasoning behind the system so the spell editor can keep growing without turning into a pile of unrelated effects.

The most important historical caveat is that there is no single ancient, standardized, documented "Celtic spell circle system" that survives as a complete technical manual. What modern games, anime, occult diagrams, and neopagan tools call a Celtic or witch circle is usually a synthesis. It draws from modern Wiccan circle casting, modern Druid ritual, Celtic-language symbols such as ogham, broader Western ceremonial geometry, folk-magic ideas of boundary and direction, and modern sigil construction. Runewitch does not claim to reconstruct an ancient closed tradition. It uses a respectful design language inspired by real ritual structures and then translates those structures into an explicit computational grammar.

That distinction matters because it keeps the system honest. The real-world material gives us motifs: circle, center, boundary, quarter, direction, inscription, inspiration, flow, binding, repetition, and transformation. The game system gives those motifs precise mathematical semantics: points, paths, zones, scores, graph nodes, edge reactions, weights, seeds, procedural anomalies, and rendered fields.

## The Real-World Symbolic Layer

In modern Wicca, ritual commonly happens inside a circle. Britannica describes Wiccan rites as taking place in a circle, often with an altar and ritual tools such as incense, chalice, pentacle, wand, and athame. That circle is not just a shape drawn on the floor. It is a boundary, a container, and a working space. The circle separates ordinary space from ritual space, but it also creates an organized map inside that space. In many Wiccan and related neopagan forms, the circle is associated with the calling of directions or quarters, which gives the ritual field an orientation instead of treating it as a blank disk.

Modern Druidry uses the circle in a related but not identical way. The Order of Bards, Ovates and Druids describes ritual as a way of deepening awareness of the sacred and the present moment, with the circle symbolising the whole world. OBOD also describes prayers or calls to the four directions and the chanting of Awen as a call for inspiration and blessing. This gives us three design principles that are useful for a spell editor. First, the circle represents a bounded totality. Second, the four directions create a spatial grammar inside that totality. Third, inspiration is not merely an input; it is a force that changes the quality of the working.

The Awen symbol is especially useful for a magic system because it is already a diagram of emanation. The British Druid Order explains the modern Awen symbol as three rays of light from three points and connects it with the triple path of Bard, Ovate, and Druid. Historically, modern forms of the Awen symbol are strongly shaped by Druid revival and modern Druid groups, not by a continuous preserved ancient diagrammatic spell language. For Runewitch this distinction is important: Awen is not treated as a literal ancient spell opcode. It is treated as a structural idea. Three rays become a pattern of focus, emanation, and conversion. A central source can divide into multiple directed channels, or several channels can converge into one source.

Ogham gives a second useful symbolic layer. Britannica describes ogham as an alphabetic script dating from the fourth century CE, used for Irish and Pictish languages on stone monuments, with characters composed of groups of strokes or notches. Ogham is not a general-purpose fantasy rune system in the historical record; surviving inscriptions are often short names and patronymics. Still, its structure is valuable for design because it encodes meaning through stroke count, orientation, and relationship to a stem line. It is a compact glyph language built from simple linear marks. That maps naturally to a drawing editor where users create components by strokes.

Runewitch also uses Elder Futhark-inspired modifier names such as Fehu, Uruz, Ansuz, and Laguz. Those are not Celtic symbols, and the implementation does not pretend they are. They are part of the broader "witch atelier" design language the project has been building: a modular rune/sigil system that borrows from several historical alphabets and modern magical visual traditions. The important technical point is that every glyph is normalized into the same internal representation: a named component with a role, element, behavior, meaning, and point template.

The real-life concepts behind the circle can be summarized as follows in prose, because the system depends on relationships more than isolated icons. A circle makes a protected and bounded field. A center acts as the heart, source, altar, cauldron, seed, or core. A ring acts as a membrane where modifiers and guardians can be placed. The outside acts as a liminal or unstable region: useful for triggers, gates, wild forces, and anomalies, but less stable than the center. The four directions give the circle orientation. The east is often associated in modern neopagan systems with air, breath, dawn, intellect, and beginning. The south is often associated with fire, heat, will, and transformation. The west is often associated with water, depth, emotion, memory, and flow. The north is often associated with earth, body, stone, root, and stability.

This directional model is not treated as universal religious fact. It is treated as a configurable magical grammar inspired by common modern Wiccan/neopagan quarter correspondences. The implementation uses it because it makes player drawings matter spatially. A fire mark placed in the southern quarter has different quality than the same mark placed randomly. An air mark placed in the eastern quarter becomes cleaner and more stable. The system therefore rewards ritual composition rather than only symbol selection.

## From Ritual Space To Computational Space

The first translation step is coordinate space. A human draws on a canvas. The editor receives screen coordinates and converts them into a world-space drawing plane centered on the canvas. The mathematical spell circle is then represented as a set of strokes, where each stroke is an ordered sequence of two-dimensional points. In code this is the `Stroke` struct in `src/spell.rs`. A stroke stores its points, color, width, and optionally the id of a stamped component. The optional stamped id is important because the editor supports both freehand drawing and precise component stamping.

The circle itself is detected by geometry. The algorithm looks for strokes with enough points, whose first and last point are close enough to imply closure, and whose average radial deviation from a computed center is low enough to count as circular. The center is approximated from the bounding box of the stroke. The radius is the average distance from each point to that center. The deviation is the average absolute difference between each point's distance and the radius, normalized by the radius. A stroke is considered a strong ring when it is closed, large enough, and radially consistent. Among candidates, the strongest ring is the one with the best combination of radius and circularity.

Mathematically, for a candidate ring with points `p_i`, center `c`, and radius `r`, the implementation is effectively:

```text
c = (min(points) + max(points)) / 2
r = average(length(p_i - c))
deviation = average(abs(length(p_i - c) - r)) / max(r, 1)
ring_score = r * (1 - deviation)
```

This is not a perfect circle fitting algorithm such as least-squares algebraic circle fitting. It is intentionally simpler and more tolerant. A user drawing a magical circle with a mouse should not need CAD-grade precision. The algorithm rewards a closed, roughly circular gesture and avoids overfitting. The editor also provides precise ring placement tools for users who want exact circles.

Once the ring is known, the spell field is divided into zones. The center zone is inside a fraction of the radius. The ring zone covers the circle body and nearby boundary. The outside zone covers anything beyond the working circle. In code this is `SpellZone::Center`, `SpellZone::Ring`, and `SpellZone::Outside`. The zone test is based on the ratio between the point's distance from the ring center and the ring radius:

```text
ratio = distance(point, ring_center) / ring_radius
center if ratio < 0.36
ring if ratio < 1.12
outside otherwise
```

This is the first major algorithmic conversion from ritual idea to game rule. In symbolic terms, the center is the altar or heart. The ring is the inscribed boundary where modifiers live. Outside is liminal pressure. In math, those become thresholds over normalized radius.

## Glyphs As Components

Every glyph in Runewitch is represented by `RuneComponent` in `src/runes.rs`. A component has an id, name, role, element, behavior, meaning, and template. The template is a vector of `Vec2` points in a normalized local glyph coordinate system. The role determines how the glyph participates in the circle. `Core` glyphs define the elemental heart of the spell. `Modifier` glyphs alter behavior, power, stability, targeting, flow, and fusion. `Trigger` glyphs represent activation gates or delayed logic.

The built-in cores are Fire Core, Water Core, Air Core, Earth Core, and Light Core. Each one is drawn as a recognizable geometric shape rather than as a font character, because earlier versions showed missing glyph boxes when the browser font did not support rune symbols. The current system avoids that by using plain ASCII UI labels and vector templates for actual marks. The visual identity is in the drawn lines, not in a Unicode symbol.

The modifier list includes Elder Futhark-inspired names and a newer layer of classic subglyphs. The classic subglyphs exist because a spell circle needs more than nouns. It needs operators. An element says what kind of force is present. A behavior says what the force does. A subglyph is therefore an operator mark in the visual grammar.

The Arrow Vector is a directional operator. It maps to `Behavior::Direct` and the air element. In a ritual diagram, an arrow-like mark implies movement, projection, or command of vector. In math, it increases the probability that a spell behaves as an outward or targeted field. In rendering, it can support branching-vector reactions when combined with splitters.

The Amplifier Chevron maps to `Behavior::Amplify` and light. It uses stacked chevrons because repeated angles visually imply increase, echo, escalation, or raised intensity. In the graph, amplification increases power and slightly reduces stability. That tradeoff is deliberate. A spell that is only amplified without anchoring or binding becomes more volatile.

The Bind Cross maps to `Behavior::Bind` and arcane. Crossed strokes are used as a generic containment and locking mark. It improves cohesion. When combined with warding it generates a sealed-boundary reaction, which reduces raw output but greatly increases stability.

The Cycle Spiral maps to `Behavior::Cycle` and water. A spiral is a looped path, so it indicates recirculation and repetition. When it appears with flow behavior, the spell can produce recirculating-current tags and corresponding visual overlays.

The Fork Splitter maps to `Behavior::Split` and lightning. It is a branching mark. It intentionally destabilizes the spell because branching multiplies paths and creates more interaction surfaces. When combined with a directing mark, it produces branching-vector behavior.

The Converger maps to `Behavior::Converge` and arcane. It pulls force inward. In the graph it improves stability and supports focused-amplification when combined with amplification. That is the difference between a raw boost and a lens.

The Inverter Hook maps to `Behavior::Invert` and shadow. It flips phase, polarity, or expression. In symbolic terms it is a reversal mark. In the algorithm it increases power but reduces stability, because inversion introduces ambiguity. When it meets radiance, the system can produce negative-radiance behavior.

The Ward Pentacle maps to `Behavior::Ward` and light. It is not implemented as religious claim; it is implemented as a containment mark based on a widely recognizable protective geometry. When it works with bind behavior, the spell becomes a sealed boundary.

## Recognition

Recognition has two paths. If a user uses the stamp tool, the stroke records the component id directly. This makes precise editing reliable. If a user draws freehand, the system attempts template matching. The drawn points are resampled and compared to each component template after normalization. The point of this is not perfect handwriting recognition. It is forgiving magical drawing recognition.

The conceptual pipeline is:

```text
stroke -> remove rings -> normalize path -> resample -> compare against component templates -> choose best score
```

The comparison works because all glyph templates are stored as ordered point paths. A drawn path is reduced to the same kind of representation. The algorithm can then compute average point-to-point distance after normalization. The lower the average distance, the better the match. This is a practical recognizer for a small glyph library. It is not a neural recognizer and does not require training data.

The choice to keep recognition geometric is important. Users can create new components by pattern. The system stays explainable because a component is just a template path plus semantic metadata. If a glyph is not recognized, it can be debugged by looking at points, scale, closure, and stroke direction. A learned model would be less transparent and harder to tune inside a creative editor.

## Spell Compilation As A Graph

After recognition, the system compiles a `SpellGraph`. The graph stores whether the spell is active, the ring center, ring radius, core, recognized runes, and manifestation. The graph is not currently represented as an explicit adjacency-list graph type, but it behaves like a graph. The core is the central node. Recognized runes are semantic nodes. Their zone and position define implicit edges to the core and to each other through shared elements and behaviors. The renderer makes these implicit edges visible as reaction links.

The core selection rule is strict but forgiving. The compiler first looks for a recognized `Core` component in the center zone. If it finds one, the highest scoring one becomes the core. If it does not find a formal core, it looks for the highest scoring center rune and temporarily treats it as the core. This supports emergent play: a user can place an unusual glyph in the center and still get a spell, rather than failing completely.

The spell becomes active when the ring is large enough and a core exists. In code, the threshold is ring radius greater than 80 and core present. This prevents accidental tiny scribbles from generating full spells.

The manifestation is the user-facing result. It has a name, primary element, optional secondary element, color, power, stability, tags, seed, and optional anomaly. This is the semantic contract between recognition and rendering. The renderer should not need to understand handwriting. It receives a manifestation and produces a visual field.

## Power And Stability

Power and stability are separate because a magical system becomes boring if every modifier is just "more." Some marks should make a spell stronger but less controlled. Some should make it safer but less explosive. Some should transform how effects combine.

The base power is derived from circle size:

```text
power = max(ring_radius / 220, 0.45)
```

This makes larger circles naturally more potent. The base stability starts at 0.55 for active spells and 0.2 for inactive spells. Each recognized behavior then modifies power multiplicatively and stability additively. For example, Amplify multiplies power by 1.22 and subtracts a little stability. Ward adds a large amount of stability without increasing power. Randomize increases power but heavily reduces stability. Anchor slightly reduces output but stabilizes the whole field.

This is a deliberate game-design choice. Multiplicative power creates synergy and risk. Additive stability creates a bounded control score. Final power is capped, and final stability is clamped. The result is expressive without becoming infinite.

## Quarter Alignment

Quarter alignment converts the ritual idea of directions into geometry. The compiler subtracts the ring center from each rune center, so the spell's own circle is the coordinate system. Then it determines which quadrant dominates. If absolute `x` is larger than absolute `y`, the mark is east or west depending on sign. If absolute `y` is larger, it is north or south depending on sign.

The current mapping is:

```text
east  -> air
south -> fire
west  -> water
north -> earth
```

When an element is placed in its aligned quarter, power gets a small multiplier and stability gets a bonus. The tag `quartered` is added. If a rune is close to the center, the tag `centered` is added and a small stability bonus is given. This makes placement meaningful. The same glyph can participate differently depending on whether it is central, ring-bound, aligned with its quarter, or outside the circle.

This is the clearest example of ritual logic becoming math. "Call air in the east" becomes "if element is Air and the position vector is east-dominant, add a stability bonus and tag the graph." The implementation is not mystical internally. It is spatial classification.

## Fusion Rules

Fusion rules handle common elemental combinations. They are fixed on purpose. Fire plus water can become Steam Veil. Fire plus earth can become Lava Bloom. Earth plus air can become Sandstorm. Water plus lightning can become Conductive Storm. Light plus shadow can become Eclipse Field. These are not meant to cover every possibility. They provide a stable base language so the player can learn the system.

A fusion rule contains two input elements, a name, a primary output element, a secondary output element, and tags. The compiler checks whether the recognized element set contains both inputs. If it does, the manifestation name, primary, secondary, color, tags, seed, and output effect are shaped by that fusion.

The current fusion table is intentionally readable. It is better for the base system to be learnable before anomaly logic complicates it. A player should eventually know that water and lightning tends toward conductivity, or fire and air tends toward firestorm behavior. Predictable fusion is the grammar. Anomaly is the poetry.

## Behavior Reactions

Behavior reactions are different from elemental fusions. A fusion says what elements become together. A behavior reaction says how operators interact. Amplify plus Converge becomes focused-amplification. Split plus Direct becomes branching-vector. Cycle plus Flow becomes recirculating-current. Bind plus Ward becomes sealed-boundary. Invert plus Radiate becomes negative-radiance. Shatter plus Freeze becomes brittle-fracture.

These reactions are not just names. They alter power, stability, and tags. The tags are later read by the renderer. For example, branching-vector can spawn extra lightning-style visual behavior. Recirculating-current can spawn a current overlay. Sealed-boundary can spawn arcane containment. The tags are therefore a bridge between symbolic compilation and visual generation.

This layer is why particles can "interact" at the design level. GPU particles are not currently simulating collisions with each other as a fluid solver would. Instead, the spell graph detects semantic interactions before rendering and spawns combined fields. That approach is cheaper, deterministic, and artistically controllable. The perceived interaction comes from the graph: the system knows that a splitter and arrow create branch behavior, so it creates a different effect layer than either one alone.

## Procedural Anomalies

The anomaly system exists because a magic editor should sometimes create something nobody fully predicted. However, it must not be random noise. If the same user draws the same circle, the same anomaly should happen. That means anomalies are procedural and seeded, not arbitrary per-frame randomness.

The compiler derives anomaly probability from the recognized glyph set, element set, roles, zones, behaviors, power, stability, and manifestation seed. The seed is built from the recognized component ids and a salt. The anomaly system mixes role weights, zone weights, behavior hashes, and the seed into an entropy value. It then computes a normalized chaos value and combines it with pressure. Pressure increases when power is high or stability is low. Opposing elements, outside-zone glyphs, and trigger glyphs lower the anomaly threshold.

In prose, this means the system asks: is the spell complex enough, unstable enough, contradictory enough, or liminal enough to do something weird?

In math-like form:

```text
role_mix = sum(role weight)
zone_mix = sum(zone weight)
behavior_mix = folded hash of behavior ids
entropy = seed xor role_mix * A xor zone_mix * B xor behavior_mix
chaos = hash01(entropy, rune_count)
pressure = clamp(power / 5, 0, 1.4) + max(1 - stability, 0)
threshold = lower when opposites, outside marks, or triggers exist
anomaly if chaos + pressure * 0.18 >= threshold
```

The anomaly kind is selected from the entropy value. Current kinds include Paradox, Singularity, Wild Bloom, Echo, Fracture, and Transmutation. The anomaly also has intensity and phase. Intensity controls strength. Phase controls orientation and offset. These values are stored in the manifestation so the renderer can generate matching visuals.

This is "not pre-programmed" in the important sense. The system does not contain a table saying "if Fehu plus Arrow plus Water then exact effect X." Instead, it derives a state from the whole graph. The categories are named, but their occurrence depends on the emergent structure of the drawing.

## Rendering

Rendering is intentionally separate from compilation. The compiler produces semantic data. The renderer reads that data and constructs a Bevy scene.

The current implementation uses Bevy, `bevy_hanabi`, and `bevy_water`. Hanabi provides GPU particle effects for fire, smoke, wind, lightning, shadow, arcane overlays, dust, and anomaly fields. Bevy Water provides shader-driven water surfaces with waves instead of fake blue particles. Meshes provide solid structure where particles are not enough: spell rings, core sigils, earth plates, rocks, pillars, air ribbons, ice crystals, and reaction links.

The core is rendered as both an orb and as the actual recognized core glyph drawn in 3D. The component template is transformed from its normalized two-dimensional point space into the spell plane. Consecutive points become small cylinder segments. This makes the center of the spell visually readable. The core is not just implied by particles; it is visible as a sigil.

The spell base is rendered as layered torus rings. Each ring is emissive and rotates at a slightly different speed. This makes the circle feel like a working field rather than a static outline. The ring radius comes from the recognized drawing, so large circles produce physically larger effects.

Fire uses a Hanabi plume with strong emissive colors, upward acceleration, and smoke. Water uses a real shader surface plus spray. Air uses multiple layers: visible translucent ribbon meshes and several orbit emitters at different heights and radii, so it reads as wind shear and vortex instead of "green star." Earth uses a raised ground plate, rocks, pillars, and dust. Light uses star-ray orbit particles. Lightning uses fast branching orbit-like particles. Ice uses crystals plus cold radiance. Shadow uses mist. Arcane uses portal-like orbit fields.

Reaction rendering makes graph interactions visible. Every recognized rune becomes a node in 3D space. Its 2D position relative to the spell circle is scaled into the 3D plane. A line is spawned from the center to that node. Behavior changes the node height: amplify rises, split rises differently, converge sits closer, anchor sinks. This creates a readable spell network in the preview and cast view.

Anomaly rendering adds procedural rings and a matching particle field. Paradox, Singularity, Wild Bloom, Echo, Fracture, and Transmutation each tint the anomaly differently. The ring count, orientation, radius, particle rate, lifetime, and color are driven by the anomaly intensity and phase. The goal is that an anomaly feels like a disturbance in the field, not just another element.

## The Editor Interface

The editor is not a dev demo. It is meant to behave like a creative tool. The left side contains tools and the glyph library. The right side contains preview, inspector, and actions. The glyph list was changed to fixed-height compact entries because long meanings were resizing the UI and pushing controls down. Full meanings remain part of component metadata and can be shown elsewhere, but the palette itself now shows the operational information needed while drawing: name, role, element, and behavior.

The preview viewport is a second Bevy camera rendered into a UI viewport. It shows the same compiled spell scene while the user stays in edit mode. This restores the old web prototype's idea of immediate feedback, but with the Bevy renderer. The full cast mode still uses the main 3D camera and supports side, three-quarter, top, and orbit views.

The editor supports freehand drawing, precise circle placement, component stamping, erasing parts of strokes, grid snapping, guide lines, adjustable brush size, stamp size, eraser size, and grid size. These are not cosmetic. They support the recognition model. A user can freehand when they want expression, stamp when they need exact recognition, use guides when they need centrality, and use snap when they need structured circle geometry.

## Why The Design Chooses These Tradeoffs

Runewitch treats magic as a visual programming language. That does not mean it should look like code. It means the player composes a graph by drawing. A spell circle is the canvas, a core is the root node, glyphs are operators, placement is spatial metadata, and the renderer is the execution engine.

The system avoids relying only on preset buttons because the user goal is drawing circles and components. It also avoids relying only on freehand recognition because a serious editor needs precision tools. The hybrid approach is the right compromise: draw when you want, stamp when you need, erase partially, preview continuously.

The system avoids making every element a generic particle emitter because that destroys identity. Fire needs plume, smoke, heat, and bloom-like emissive color. Water needs a surface and wave shader. Air needs ribbons, shear, and motion. Earth needs mass. Ice needs geometry. Arcane needs orbit and field behavior. Shadow needs mist. Lightning needs branching speed. When everything is just points, the elements stop being elements.

The system also avoids making every combination a hardcoded spell. Hardcoded fusions are useful for stable learning, but if all outcomes are fixed the editor becomes a recipe book. The anomaly layer gives the system a controlled unknown. It is deterministic, explainable, and seeded, but it can still surprise because it depends on the whole graph rather than one pair of glyphs.

The result is a layered magical grammar. The real-world inspiration supplies ritual structure: circle, center, direction, boundary, inscription, inspiration, and transformation. The algorithm supplies precision: geometry, scoring, zones, roles, weights, graph reactions, seeded anomalies, and render generation. The player supplies intent by drawing.

## Current Source Anchors In The Code

The symbolic component library lives in `src/runes.rs`. This file defines elements, behaviors, roles, core templates, classic subglyph templates, and rune-like modifier templates.

The compiler lives in `src/spell.rs`. This file detects rings, recognizes glyphs, assigns zones, selects a core, computes power and stability, applies quarter alignment, resolves fusion rules, applies behavior reactions, and derives procedural anomalies.

The editor and UI live in `src/editor.rs`. This file handles drawing, stamping, erasing, UI buttons, scrollable panels, preview viewport, inspector text, grid, guides, snapping, camera switching, and cast-view modes.

The runtime visual execution lives in `src/real_effects.rs`. This file converts the compiled manifestation into Bevy meshes, water materials, Hanabi particle effects, rendered core sigils, reaction nodes, reaction links, and anomaly fields.

The browser build is controlled by `Trunk.toml` and `Cargo.toml`. WebGPU is enabled because Hanabi needs compute/storage-buffer support. Audio is disabled because the app does not need sound yet and browsers block `AudioContext` startup before user gestures. Bloom was removed because the current browser adapter failed Bevy's bloom texture allocation. The glow is now achieved with emissive materials and colors rather than a post-processing bloom pass.

## References Used For The Symbolic Model

Britannica, "Wicca": https://www.britannica.com/topic/Wicca

Order of Bards, Ovates and Druids, "The Use of Rituals": https://druidry.org/druid-way/teaching-and-practice/use-ritual-druidry

Britannica, "Ogham writing": https://www.britannica.com/topic/ogham-writing

Britannica, "Runic and ogham alphabets": https://www.britannica.com/topic/alphabet-writing/Runic-and-ogham-alphabets

British Druid Order, "Awen - The Holy Spirit of Druidry": https://www.druidry.co.uk/awen-the-holy-spirit-of-druidry/

Bevy official project site: https://bevy.org/

Hanabi GPU particle system for Bevy: https://github.com/djeedai/bevy_hanabi

Bevy Water dynamic ocean material: https://github.com/Neopallium/bevy_water
