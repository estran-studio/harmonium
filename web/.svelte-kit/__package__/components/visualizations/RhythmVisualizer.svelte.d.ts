declare const RhythmVisualizer: import("svelte").Component<{
    rhythmMode?: number;
    primarySteps?: number;
    primaryPulses?: number;
    primaryRotation?: number;
    primaryPattern?: boolean[];
    secondarySteps?: number;
    secondaryPulses?: number;
    secondaryRotation?: number;
    secondaryPattern?: boolean[];
    currentStep?: number;
    currentBar?: number;
    rhythmDensity?: number;
    rhythmTension?: number;
    size?: number;
}, {}, "">;
type RhythmVisualizer = ReturnType<typeof RhythmVisualizer>;
export default RhythmVisualizer;
