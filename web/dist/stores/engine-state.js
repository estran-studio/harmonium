// Reactive Svelte stores for engine state
import { writable, derived } from 'svelte/store';
import { createEmptyState } from '../bridge';
// Main engine state store
export const engineState = writable(createEmptyState());
// Bridge instance store
export const bridge = writable(null);
// Derived stores for convenience
export const isPlaying = derived(bridge, ($bridge) => $bridge?.isConnected() ?? false);
export const currentChord = derived(engineState, ($state) => $state.currentChord);
export const currentMeasure = derived(engineState, ($state) => $state.currentMeasure);
export const currentStep = derived(engineState, ($state) => $state.currentStep);
export const isEmotionMode = derived(engineState, ($state) => $state.isEmotionMode);
// Calculated BPM from arousal (70 + arousal * 110)
export const calculatedBpm = derived(engineState, ($state) => 70 + $state.arousal * 110);
// Current rhythm mode (depends on control mode)
export const currentRhythmMode = derived(engineState, ($state) => $state.rhythmMode);
// Progression chords (reactive array)
export const progressionChords = writable([]);
// Helper to sync bridge state to stores
export function syncBridgeToStores(bridgeInstance) {
    bridge.set(bridgeInstance);
    return bridgeInstance.subscribe((state) => {
        engineState.set(state);
    });
}
// Helper to reset all stores
export function resetStores() {
    engineState.set(createEmptyState());
    bridge.set(null);
    progressionChords.set([]);
}
