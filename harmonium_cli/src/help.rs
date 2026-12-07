//! Help system for Harmonium CLI

use colored::Colorize;

/// Print main help message
pub fn print_help() {
    println!();
    println!("{}", "Harmonium CLI - Interactive Generative Music Engine".bold().cyan());
    println!("{}", "=".repeat(60).dimmed());
    println!();

    print_section(
        "CONTROL MODES",
        &[
            ("emotion", "Switch to emotion mode (EmotionMapper translates to musical params)"),
            (
                "emotion <a> <v> <d> <t>",
                "Set emotions: arousal valence density tension → BPM, patterns, etc.",
            ),
            ("emotion a+0.1 v-0.2", "Réglage relatif des courbes [dynamics] du profil"),
            ("direct", "Switch to direct mode (bypass EmotionMapper, set params directly)"),
        ],
    );

    print_section(
        "GLOBAL PARAMETERS",
        &[
            ("set bpm <40-300>", "Set BPM (overrides emotion-mapped BPM)"),
            ("set volume <0-1>", "Set master volume"),
            ("set time <n/d>", "Set time signature (e.g., 4/4)"),
            ("set rhythm|harmony|melody <on|off>", "Enable or disable a generation module"),
            ("set lookahead <bars>", "Bars composed ahead of the playhead (minimum 4)"),
        ],
    );

    print_section(
        "BEAT, SWING & TEMPO (phase 0)",
        &[
            ("beat", "Métronome visuel calé sur BeatInfo (Entrée/Échap/q/Ctrl+C pour sortir)"),
            ("swing <0.5-0.75>", "Swing des croches (0.5 = droit ; effet à la prochaine mesure)"),
            (
                "swing clear",
                "Rend le swing au profil (courbe selon le tempo) ; effet à la prochaine mesure",
            ),
            (
                "tempo <bpm> [pulses]",
                "Rampe vers le tempo audible (défaut : saut, moteur borné à 40–300)",
            ),
            ("tempo off", "Retour au tempo des mesures"),
        ],
    );

    print_section(
        "PROFILS",
        &[
            ("style <identifiant|dossier>", "Charge un profil validé ; défaut reel_quebecois"),
            (
                "percussion <0|1|2>",
                "Densité de percussion (0 = grave seule ; 1 = standard ; 2 = ornée)",
            ),
            (
                "set density <0..1>",
                "Densité de texture (accords, basse, percussion selon le profil) ; effet à la prochaine mesure",
            ),
            (
                "intensity <0..1>",
                "Énergie, articulation, percussion et accords ; effet à la prochaine mesure",
            ),
            (
                "variant <groupe> <indice|nom>",
                "Impose la variante de session (indice ou nom dans [[session.variants]]) au groupe, quelle que soit la graine",
            ),
            ("variant clear", "Rend les groupes de session au tirage de la graine"),
            (
                "variant next <groupe> <nom>",
                "Change la variante du groupe à la prochaine frontière de chorus, sans repartir de la mesure 1",
            ),
            (
                "variant redraw [groupe…]",
                "Retire au hasard les groupes d'habillage (sauf ceux listés) à la prochaine frontière de chorus",
            ),
            ("seed <u64>", "Fixe le seed de session et régénère depuis la mesure 1"),
            ("seed new", "Tire un nouveau seed au hasard et repart de la mesure 1"),
        ],
    );

    print_section(
        "MIXER",
        &[
            ("set gain <ch> <0-1>", "Set channel gain (ch: 0-4)"),
            (
                "set mute <ch>",
                "Mute channel (0=melody, 1=chords, 2=bass, 3=percussion_low, 4=percussion_high)",
            ),
            ("set unmute <ch>", "Unmute channel"),
            ("set route <ch> <bank>", "Route a channel to a SoundFont bank (-1 = bank 0)"),
            ("set output <mute|unmute>", "Silence the output (generation keeps running)"),
            ("set transport <pause|play>", "Pause the music; played notes still sound"),
        ],
    );

    print_section(
        "TIMELINE (timeline engine only)",
        &[
            ("seek <bar>", "Seek to a bar, replaying the generator deterministically"),
            ("seek <bar> soft", "Move the playhead only, without recomposing"),
            ("loop <start> <end>", "Loop playback between two bars"),
            ("loop off", "Clear loop region"),
        ],
    );

    print_section(
        "RECORDING",
        &[
            ("record wav", "Start WAV recording"),
            ("record midi", "Start MIDI recording"),
            ("record musicxml", "Start MusicXML recording"),
            ("stop", "Stop all recordings"),
            ("stop <format>", "Stop specific format (wav|midi|musicxml)"),
        ],
    );

    print_section(
        "UTILITY",
        &[
            ("state | show | status", "Show current engine state"),
            ("reset", "Reset engine to defaults"),
            ("reset bpm", "Clear BPM override, return to emotion-mapped BPM"),
            ("help | ?", "Show this help message"),
            ("quit | exit", "Exit the CLI"),
        ],
    );

    println!();
    println!("{}", "KEYBOARD SHORTCUTS:".bold().yellow());
    println!("  {} - Autocomplete commands and parameters", "Tab".green());
    println!("  {} - Quit immediately", "Ctrl+C".green());
    println!("  {} - Navigate command history", "↑/↓".green());

    println!();
    println!("{}", "EXAMPLES:".bold().yellow());
    println!("  {}", "set bpm 140".green());
    println!("  {}", "emotion 0.9 0.5 0.7 0.6    # High arousal, neutral valence".green());
    println!("  {}", "emotion a+0.1 t-0.2        # Increase arousal, decrease tension".green());
    println!("  {}", "style gigue_quebecoise".green());
    println!("  {}", "seek 4                         # Jump to bar 4".green());
    println!("  {}", "seek 2 soft                    # Replay composed bar 2".green());
    println!("  {}", "loop 4 8                       # Loop bars 4-8".green());
    println!("  {}", "record midi output.mid".green());
    println!();
}

/// Print help for a specific command
pub fn print_command_help(command: &str) {
    println!();

    match command {
        "set" => {
            println!("{}", "SET COMMAND".bold().cyan());
            println!("{}", "=".repeat(60).dimmed());
            println!();
            println!("Sets a specific engine parameter.");
            println!();
            println!("{}", "SYNTAX:".bold());
            println!("  set <parameter> <value>");
            println!();
            println!("{}", "AVAILABLE PARAMETERS:".bold());
            println!("  {}  - BPM (40-300)", "bpm".green());
            println!("  {}  - Master volume (0-1)", "volume".green());
            println!("  {}  - Time signature (e.g., 4/4)", "time".green());
            println!("  {}  - Module on/off: set rhythm|harmony|melody on|off", "rhythm".green());
            println!("  {}  - Channel gain: set gain <ch> <0-1>", "gain".green());
            println!("  {}  - Channel mute/unmute: set mute|unmute <ch>", "mute".green());
            println!(
                "  {}  - Channel to bank: set route <ch> <bank> (-1 = bank 0)",
                "route".green()
            );
            println!("  {}  - Silence the output: set output mute|unmute", "output".green());
            println!(
                "  {}  - Pause the music, played notes still sound: set transport pause|play",
                "transport".green()
            );
            println!("  {}  - Writehead lookahead in bars (minimum 4)", "lookahead".green());
            println!(
                "  {}  - Texture density (0-1), read by the profile's density curves",
                "density".green()
            );
            println!("  {}  - Session seed (see also: seed new)", "seed".green());
        }

        "variant" => {
            println!("variant <groupe> <indice|nom> : impose la variante `indice` (ou de ce nom) de [[session.variants]] au groupe,");
            println!("quelle que soit la graine ; les autres groupes gardent leur tirage. Rejoue depuis la mesure 1.");
            println!("variant clear : rend tous les groupes au tirage de la graine.");
            println!("variant next <groupe> <nom> : change la variante à la prochaine frontière de chorus, sans rejeu ;");
            println!("refusé si le groupe règle le tempo, la tonalité, l'arc ou des presets Odin.");
            println!("variant redraw [groupe…] : retire au hasard les groupes d'habillage, sauf ceux listés, à la même frontière.");
        }

        "intensity" => {
            println!("intensity <0..1> : énergie du style ; 0.5 conserve le rendu par défaut.");
            println!(
                "Tempo borné autour du style, notes plus sèches, accents et percussion plus forts."
            );
            println!("L'air courant garde ses hauteurs ; la nouvelle distribution de cellules attend l'air suivant.");
        }

        "emotion" => {
            println!("{}", "EMOTION MODE".bold().cyan());
            println!("{}", "=".repeat(60).dimmed());
            println!();
            println!("Control the engine using emotional parameters.");
            println!("EmotionMapper translates emotions to musical parameters.");
            println!();
            println!("{}", "SYNTAX:".bold());
            println!("  emotion                          - Switch to emotion mode");
            println!("  emotion <arousal> <valence> <density> <tension>");
            println!();
            println!("{}", "PARAMETERS:".bold());
            println!("  {}  - Energy level (0-1) → affects BPM", "arousal".green());
            println!("  {}  - Mood (-1=sad, +1=happy) → affects harmony", "valence".green());
            println!("  {}  - Rhythmic complexity (0-1)", "density".green());
            println!("  {}  - Harmonic dissonance (0-1)", "tension".green());
            println!();
            println!("{}", "EXAMPLES:".bold());
            println!("  emotion 0.9 0.7 0.6 0.3    # High energy, happy, moderate density");
            println!("  emotion 0.3 -0.5 0.2 0.6   # Low energy, sad, sparse, tense");
        }

        "record" => {
            println!("{}", "RECORDING".bold().cyan());
            println!("{}", "=".repeat(60).dimmed());
            println!();
            println!("Record engine output to file.");
            println!();
            println!("{}", "SYNTAX:".bold());
            println!("  record <format> [filename]");
            println!("  stop                         - Stop all recordings");
            println!();
            println!("{}", "FORMATS:".bold());
            println!("  {}  - Waveform audio", "wav".green());
            println!("  {}  - MIDI sequence", "midi".green());
            println!("  {}  - MusicXML notation", "musicxml".green());
            println!();
            println!("{}", "EXAMPLES:".bold());
            println!("  record wav output.wav");
            println!("  record midi groove.mid");
            println!("  stop");
        }

        "swing" => {
            println!("{}", "SWING".bold().cyan());
            println!("{}", "=".repeat(60).dimmed());
            println!();
            println!("Règle le swing des paires de croches (phase 0, D3).");
            println!();
            println!("{}", "SYNTAX:".bold());
            println!("  swing <0.5-0.75>");
            println!("  swing clear");
            println!();
            println!("0.5 = droit, 0.6 ≈ swing marqué. Hors plage : borné et signalé.");
            println!("Prend effet à la prochaine mesure générée.");
            println!(
                "Le rapport demandé vaut pour toutes les pistes et l'emporte sur la courbe de swing \
                 selon le tempo du profil (jusqu'à `swing clear`, `reset` ou à un autre profil)."
            );
            println!(
                "`swing clear` rend le swing au profil (courbe selon le tempo, ou rapport de la \
                 variante de session), sans repartir de la mesure 1."
            );
            println!();
            println!("{}", "EXAMPLES:".bold());
            println!("  swing 0.6");
        }

        "tempo" => {
            println!("{}", "TEMPO".bold().cyan());
            println!("{}", "=".repeat(60).dimmed());
            println!();
            println!("Tempo audible du playback (phase 0, D4), distinct du");
            println!("`set bpm` (tempo nominal des mesures générées).");
            println!();
            println!("{}", "SYNTAX:".bold());
            println!("  tempo <bpm> [pulses]");
            println!("  tempo off                    - retour au tempo des mesures");
            println!();
            println!("Sans `pulses` : saut à la prochaine pulse. Avec `pulses` :");
            println!("rampe linéaire atteignant la cible à la N-ième frontière.");
            println!("Le moteur borne à 40–300 BPM. `EngineReport.bpm` suit l'audible.");
            println!();
            println!("{}", "EXAMPLES:".bold());
            println!("  tempo 200 8");
            println!("  tempo off");
        }

        "beat" => {
            println!("{}", "BEAT".bold().cyan());
            println!("{}", "=".repeat(60).dimmed());
            println!();
            println!("Métronome visuel calé sur `BeatInfo` (~60 lectures/s) :");
            println!("mesure, pulse, barre de phase, marqueur de temps fort.");
            println!("Aucune décision sur `Instant::now` : seule `BeatInfo` compte.");
            println!();
            println!("{}", "SYNTAX:".bold());
            println!("  beat");
            println!();
            println!("Sortie : Entrée, Échap, q ou Ctrl+C (retour au REPL).");
        }
        "style" => {
            println!("{}", "STYLE".bold().cyan());
            println!("{}", "=".repeat(60).dimmed());
            println!();
            println!("Charge un profil embarqué ou un dossier validé.");
            println!("La grille, la forme, les instruments et la dynamique viennent du profil.");
            println!();
            println!("{}", "SYNTAX:".bold());
            println!("  style <identifiant|dossier>");
        }

        "percussion" => {
            println!("{}", "PERCUSSION".bold().cyan());
            println!("{}", "=".repeat(60).dimmed());
            println!();
            println!("Règle la densité de percussion (D9) :");
            println!("  0 = percussion grave sur 0 et 8");
            println!("  1 = percussion grave 0, 4, 8, 12 + percussion aiguë 2, 6, 10, 14 (défaut)");
            println!("  2 = percussion grave 0, 4, 8, 12 + percussion aiguë doublée (2, 3, 6, 7, 10, 11, 14, 15)");
            println!();
            println!("{}", "SYNTAX:".bold());
            println!("  percussion <0|1|2>");
        }
        _ => {
            println!("{}", format!("No detailed help available for '{}'", command).yellow());
            println!("Type {} for a list of all commands.", "help".green());
        }
    }

    println!();
}

/// Print a help section with commands
fn print_section(title: &str, commands: &[(&str, &str)]) {
    println!("{}", title.bold().yellow());
    for (cmd, desc) in commands {
        println!("  {:<30} {}", cmd.green(), desc.dimmed());
    }
    println!();
}
