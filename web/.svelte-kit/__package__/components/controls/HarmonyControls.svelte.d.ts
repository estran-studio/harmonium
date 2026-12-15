import type { HarmoniumBridge, EngineState } from '../../bridge';
type $$ComponentProps = {
    bridge: HarmoniumBridge;
    state: EngineState;
    harmonyValence: number;
    harmonyTension: number;
};
declare const HarmonyControls: import("svelte").Component<$$ComponentProps, {}, "harmonyTension" | "harmonyValence">;
type HarmonyControls = ReturnType<typeof HarmonyControls>;
export default HarmonyControls;
