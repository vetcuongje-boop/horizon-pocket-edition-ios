# Punchy Rust voor Horizon — onvolledige preview

Dit is **geen volledige port van Punchy 3.1b**. De originele JAR is geïnventariseerd met REA, alle 894 Java-klassen zijn geïmporteerd/geanalyseerd met Ghidra en de Java-code is lokaal gedecompileerd. Dat bewijst de statische dekking, niet dat ieder gedrag al begrepen of gereproduceerd is.

## Wat er nu staat

- Een zelfstandige Rust-animatiekern: clipformaat, expressies, 30 easingcurves, onafhankelijke kanalen, legacy/v2-coördinaten, pre/post-rotaties, interpolatie, effecten, geluidscursor en onderbroken crossfades.
- Actiecoördinatie en een gedeeltelijke implementatie van attack/mining/equip/inspect/bow/crossbow/shield/trident/spear/eat/drink, plus item-specifieke `use_bucket`-/`throw_item`-/`throw_fishing_rod`-clipselectie met gangbare aliases en generieke fallback voor resource packs.
- Parsing van Punchy's tuningtemplate, handed clipselectie, combo's en een deel van item/group-configuratie.
- Een revisiegepinde Horizon-adapter met de herstelde camera/body/arm-hiërarchie, griptransformaties, standaard itemaanhechting en third-person itemdisplaycontext. Punchy 0.1.9 voegt instelbare derde-persoons camera-afstand en aim-yaw/-pitch toe, plus een zachte actiezoom bij aanval, mijnen, gebruiken, sprinten, zwemmen, springen/vallen en (elytra-/creative-)vlucht; de aim draait licht mee met zijwaartse beweging en de actieve hand; een actieve clip met `camera`-rotatietrack stuurt ook het third-person aim mee, terwijl Horizon de normale botsingsclip behoudt. De eerste-persoons handen krijgen bovendien een lichte idle-/loopbeweging en aparte zwem-/lucht-/vluchthoudingen onder de authored acties; het lokale derde-persoons model krijgt een subtiele adem-/gait-overlay, aparte zwem-/vluchthouding en handgerichte attack/mining/use/bow-pose, zonder Horizon-emotes of poses van andere mods te vervangen. Bij actieve clips worden positie-, rotatie- en schaaltracks van `head`, `body`, beide armen en beide benen op het lokale model gelaagd wanneer die tracks bestaan. Bewegingsclips worden per staat gekozen; ontbrekende tracks en fallback-acties blijven procedurele previews. De volledige procedurele en speciale renderlagen ontbreken nog. De eerdere Horizon-poseadapter blijft als vergelijkingsoptie beschikbaar.
- In Options > Mods > Punchy zijn afstand (0,5×–2,5×), yaw (−45°–45°), pitch (−35°–35°) en automatische framing instelbaar; camera-afstand blijft door Horizon's normale zichtvorm-clipping begrensd.
- PunchyStudio-preview: de instellingen kunnen ingebedde clips afspelen en cyclen, pauzeren, 5% voor-/achteruit scrubben en stoppen met crossfade. De bewegingssectie bevat directe previewknoppen voor idle, lopen, rennen, springen/vallen, zwemmen, vliegen en overige ondersteunde toestanden; een ontbrekende clip wordt expliciet gemeld. `Body motion clip influence` stelt de blend van authored third-person bewegingsclips in (0–1, standaard 0,35). Dit is nog geen keyframe-/profieleditor.
- De 223 standaardclips, skelethiërarchie en tuning worden ingebed. Een geselecteerd resource pack kan clips toevoegen of vervangen met `assets/punchy/animations/animations.json` (`punchy:animations/animations.json`); gebruik **Reload animations** na het wijzigen van packs. Overrides worden op naam samengevoegd met de standaardclips. Een optionele native Punchy-tuningoverlay kan via `assets/minecraft/punchy/compat/tuning_template.json`; objecten worden recursief samengevoegd, `customGroups` en `default_animations` op respectievelijk `name` en `type`, en overige arrays vervangen de ingebouwde array. Dit blijft een overlay van Punchy's tuningdocument, geen Fluid & Foolish-profiel- of mixinimporter. Als body-animatie kiest de adapter passende clips op basis van de staat (looped `punchy_moves_idle_random_N`-clips worden per idle-sessie gekozen; biome-idles kunnen `punchy_moves_idle_biome_<biome>` of `idle_<biome>` heten; camera-turns kunnen `punchy_moves_camera_turn_left/right` of `camera_turn_left/right` heten; daarnaast `punchy_moves_idle`, `punchy_moves_walk`, optioneel `punchy_moves_trot`, `punchy_moves_sprint`/`punchy_moves_run` met optionele `_left`/`_right`/`_backward`, `_start`/`_stop`-overgangen voor lopen/trot/sprint, start-/eindclips voor lopen op water en optionele landingsclips, `punchy_moves_jump`/`hoprun`, `punchy_moves_fall`, aparte `punchy_moves_creative_flight`/`punchy_moves_elytra_flight` met optionele start-/stopclips, `punchy_moves_dive`/`punchy_moves_mace_fall`, `punchy_moves_float`, `punchy_moves_climb`, `swiming`/`swiming-bk` of `swiming_above`/`swiming_above-bk`); zwemmen boven en onder water wordt apart gekozen. Beweging achteruit op water gebruikt aparte clips als ze aanwezig zijn; creative- en elytra-vlucht worden apart geselecteerd. Ontbrekende bewegingen vallen terug op de procedurele preview. Tijdens het spelen zijn geen Punchy-JAR, Java, Fabric of losse Punchy-configuratiebestanden nodig.

## Grenzen

De volledige editor, profielmixing en Fluid & Foolish-specifieke tuning ontbreken. De resource-pack-ingang hierboven kan clips toevoegen/vervangen en het native Punchy-tuningdocument overlayen; dit is geen automatische installer/importer voor de Fluid & Foolish-bestandsindeling of haar profiel-/mixregels. Ook alle samengestelde handovergangen, volledige locomotion/gait, uitgebreidere derde-persoons lichaamsanimaties dan de lokale gait/clip-part-overlay, laterale/verticale camera-plaatsing en rijkere actievolgende framing dan afstand/aim, itemmodelsystemen, physics, overlays, particles en compatibiliteitslagen ontbreken of zijn slechts gedeeltelijk onderzocht/geport. De consume/mining-v2-fasecontrollers zijn nu gekoppeld aan de client: start, herhaling en einde zijn in een tijdelijke spelwereld getest voor eten, drinken en mijnen. Complexe equip-/offhandsnapshots en alle onderbrekingscombinaties vereisen nog aanvullende validatie. De geluidscursor speelt namespaced `sound_effects` uit geselecteerde clips via de client-audio-API af; ongenamespacete Punchy-cues en hun oorspronkelijke sound-definities zijn niet ingebed en worden bewust overgeslagen. De adapter bewaart nu doorlopende uitgaande animaties bij onderbrekingen en mengt de lokale bottransformaties vóór de aanhechtingsketen. Volledige overeenkomst met alle PoseHandler-overlap/rebasevarianten is nog niet bewezen. De nieuwe bediening is nog een knoppenpagina, geen visuele editor met sliders of keyframevelden; directe motion-auditions en de body-clipblend zijn configureerbaar, maar niet alle interne animatie-/physicsparameters zijn blootgesteld. De afspeelsnelheid volgt de expliciete equip-/consume-/timeline-regels uit PoseHandler; eenvoudige numerieke tests dekken de grensgevallen.

De standaardrenderer gebruikt nu de herstelde skelethiërarchie. 128 matrixvergelijkingen met de oorspronkelijke Java-klasse controleren de transformaties, inclusief legacygrips met shear. Dit bewijst nog niet de volledige zichtbare gamepipeline: volledige armownership, uitgebreide procedurele beweging en alle speciale itemrenderers ontbreken. Het pakket blijft bewust als onvolledige Rust-preview aangeduid.

## Correcties in 0.1.2

De normale client gebruikt nu `Game.mining` voor mijnanimaties. Eten/drinken/mijnen spelen hun geselecteerde start-loop-end-reeks af. Ingebouwde clipherhaling wordt gerespecteerd, terwijl de expressieklok doorloopt. Succesvolle item-, blok- en entity-interacties leveren gebruikstriggers aan. De tweede arm volgt de tijdvensters voor dual-handed/lege-offhand-zichtbaarheid; camera/body-beweging blijft gedeeld bij een enkelarmige actie.

## Revisies

- Game: Minecraft 26.3.
- Horizon: `81ae4a7d8f27d38e5cabbdcda0a06b2c4b000045`.
- horizon-mixins: `ddd9700b21997c95d95ac6ee5ecafe3830cf622a`.
- Geanalyseerde JAR SHA-256: `422533a6f412c9f2f2c421f1a5e26e42825eebdf904b678c44e3f3230187de25`.

Dit verschilt van de oudere pins van Flowing Capes en Replay in deze werkmap. Hun gezamenlijke werking met deze preview is niet gevalideerd.

## Lokale preview gebruiken

Deze branch bevat op dit moment de native broncode; de 0.1.9 `.hnmod` is nog niet gebouwd. Na de latere build hoort het pakket de Rust-broncode, ingebedde animatie-/model-/tuningdata en licentievermeldingen te bevatten, zonder Java-klassen of runtime-JAR.

Installeer het uiteindelijke `.hnmod`-pakket in de bedoelde Horizon-instance en laat de launcher de native build maken. Dit is de normale bouwstap voor Horizon-native mods; er zijn geen aanvullende runtimes nodig. De gegevens worden in de gamebinary ingebouwd, dus er hoeft geen losse datamap naast de game te blijven staan.

Options → Mods → Punchy toont de previewschakelaar, animatiesnelheid, reload, handposekeuze, arm-/item-/camera-aanpassingen, automatische framing, PunchyStudio-clipbediening, bewegingsspecifieke clip-auditions en `Body motion clip influence`. Elke motion audition gebruikt de eerste beschikbare clipalias en meldt wanneer er geen clip beschikbaar is. F4 inspecteert; F8 herlaadt de ingebouwde animaties. Beide toetsen zijn in de modinstellingen te wijzigen.

De animatiegegevens zijn afkomstig uit het voor deze lokale port aangeleverde Punchy 3.1b-bestand; `LICENSE-Punchy` bewaart de oorspronkelijke vermelding. De rendereradapter bevat Horizon MIT-code; zie `LICENSE-Horizon`.

## Reproduceren

Vanaf de werkmap:

```sh
cargo test --manifest-path native/punchy/Cargo.toml --offline
cargo clippy --manifest-path native/punchy/Cargo.toml --offline --all-targets -- -D warnings
python3 native/punchy/tools/check_math_parity.py
python3 native/punchy/tools/check_matrix_parity.py
cargo run --manifest-path native/punchy/Cargo.toml --offline --example inspect -- MODS/newmods/punchy-3.1b-fabric-26.3.jar
python3.11 native/punchy/tools/package.py
```

De Java-oracle voert alleen oorspronkelijke wiskunde-/expressie-/geluidscursorklassen uit. Vereist Java 25 en de lokale JOML-library; hun paden zijn via `PUNCHY_JAVA_HOME` en `PUNCHY_JOML_JAR` instelbaar. De Java-vergelijkingen en enkele ontwikkeltests gebruiken de oorspronkelijke JAR of lokale analyse-output. Dit zijn ontwikkelhulpmiddelen; de geïnstalleerde native mod gebruikt uitsluitend zijn ingebouwde gegevens.

De native compilecontrole gebruikt een aparte export in `build/punchy-source` en een gegenereerde stage `build/punchy-stage`. Upstream-bron en echte spelerdata zijn niet aangepast. Op macOS moet `horizon-mixins apply` naar een nieuwe outputmap schrijven; atomische vervanging van een bestaande stage wordt door deze toolversie geweigerd.

De grafische smoke-test staat in `tools/runtime_smoke.py`; deze gebruikt geen Punchy-JAR en start met nieuwe tijdelijke game-/launcher-/XDG-mappen en bewaart zijn checks en screenshots in de gekozen rapportmap. Zie `reports/punchy/coverage.md`, `runtime-smoke.json`, `rust-tests.log` en `math-parity.log` voor de uitgevoerde controles en hun grenzen.
