import type { HarmoniumBridge } from '../../bridge';
type $$ComponentProps = {
    bridge: HarmoniumBridge;
    rhythmMode: number;
    rhythmSteps: number;
    rhythmPulses: number;
    rhythmRotation: number;
    rhythmDensity: number;
    rhythmTension: number;
    secondarySteps: number;
    secondaryPulses: number;
    secondaryRotation: number;
};
declare const RhythmControls: import("svelte").Component<$$ComponentProps, {}, "rhythmMode" | "secondarySteps" | "secondaryPulses" | "secondaryRotation" | "rhythmDensity" | "rhythmTension" | "rhythmSteps" | "rhythmPulses" | "rhythmRotation">;
type RhythmControls = ReturnType<typeof RhythmControls>;
export default RhythmControls;
