import type { HarmoniumBridge } from '../../bridge';
type $$ComponentProps = {
    bridge: HarmoniumBridge;
    melodySmoothness: number;
    voicingDensity: number;
};
declare const MelodyVoicingControls: import("svelte").Component<$$ComponentProps, {}, "melodySmoothness" | "voicingDensity">;
type MelodyVoicingControls = ReturnType<typeof MelodyVoicingControls>;
export default MelodyVoicingControls;
