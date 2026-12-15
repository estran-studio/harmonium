declare const ChordProgression: import("svelte").Component<{
    currentChord?: string;
    currentMeasure?: number;
    isMinorChord?: boolean;
    progressionName?: string;
    progressionChords?: string[];
    harmonyMode?: number;
}, {}, "">;
type ChordProgression = ReturnType<typeof ChordProgression>;
export default ChordProgression;
