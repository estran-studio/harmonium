declare const EmotionalControls: import("svelte").Component<{
    bridge: any;
    arousal?: number;
    valence?: number;
    density?: number;
    tension?: number;
}, {}, "arousal" | "valence" | "density" | "tension">;
type EmotionalControls = ReturnType<typeof EmotionalControls>;
export default EmotionalControls;
