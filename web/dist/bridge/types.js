// Types for the Harmonium Bridge abstraction layer
// Allows the same UI components to work with both WASM (web) and VST (postMessage) backends
// Default empty state
export function createEmptyState() {
    return {
        audioBackend: 'odin2', // Odin2 par défaut
        currentChord: 'I',
        currentMeasure: 1,
        currentStep: 0,
        isMinorChord: false,
        progressionName: '',
        progressionLength: 4,
        harmonyMode: 1,
        primarySteps: 16,
        primaryPulses: 4,
        primaryRotation: 0,
        primaryPattern: [],
        secondarySteps: 12,
        secondaryPulses: 3,
        secondaryRotation: 0,
        secondaryPattern: [],
        isEmotionMode: true,
        arousal: 0.5,
        valence: 0.3,
        density: 0.5,
        tension: 0.3,
        bpm: 120,
        rhythmMode: 0,
        enableRhythm: true,
        enableHarmony: true,
        enableMelody: true,
        enableVoicing: false,
        fixedKick: false,
        rhythmDensity: 0.5,
        rhythmTension: 0.3,
        harmonyTension: 0.3,
        harmonyValence: 0.3,
        melodySmoothness: 0.7,
        voicingDensity: 0.5,
        voicingTension: 0.3,
        channelMuted: [false, false, false, false],
        channelGains: [0.6, 1.0, 0.5, 0.4],
        key: 'C',
        scale: 'major'
    };
}
