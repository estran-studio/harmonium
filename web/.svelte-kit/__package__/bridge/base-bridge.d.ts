import type { HarmoniumBridge, EngineState, AudioBackendType } from './types';
/**
 * Abstract base class providing shared functionality for Harmonium bridges.
 * Subclasses must implement communication-specific methods.
 */
export declare abstract class BaseBridge implements HarmoniumBridge {
    protected currentState: EngineState;
    protected subscribers: Set<(state: EngineState) => void>;
    constructor(initialState: EngineState);
    abstract connect(sf2Data?: Uint8Array, backend?: AudioBackendType): Promise<void>;
    abstract disconnect(): void;
    abstract isConnected(): boolean;
    abstract getAvailableBackends(): AudioBackendType[];
    /**
     * Send a command to the engine backend.
     * Subclasses implement this to handle their specific communication mechanism.
     */
    protected abstract sendCommand(method: string, ...args: unknown[]): void;
    /**
     * Update the current state and notify all subscribers.
     */
    protected updateState(updates: Partial<EngineState>): void;
    /**
     * Notify all subscribers of state changes.
     */
    protected notifySubscribers(): void;
    useEmotionMode(): void;
    useDirectMode(): void;
    setArousal(value: number): void;
    setValence(value: number): void;
    setDensity(value: number): void;
    setTension(value: number): void;
    setAlgorithm(mode: number): void;
    setHarmonyMode(mode: number): void;
    setPolySteps(steps: number): void;
    setDirectBpm(value: number): void;
    setDirectEnableRhythm(enabled: boolean): void;
    setDirectEnableHarmony(enabled: boolean): void;
    setDirectEnableMelody(enabled: boolean): void;
    setDirectEnableVoicing(enabled: boolean): void;
    setDirectFixedKick(enabled: boolean): void;
    setDirectRhythmMode(mode: number): void;
    setDirectRhythmSteps(steps: number): void;
    setDirectRhythmPulses(pulses: number): void;
    setDirectRhythmRotation(rotation: number): void;
    setDirectRhythmDensity(density: number): void;
    setDirectRhythmTension(tension: number): void;
    setDirectSecondarySteps(steps: number): void;
    setDirectSecondaryPulses(pulses: number): void;
    setDirectSecondaryRotation(rotation: number): void;
    setAllRhythmParams(mode: number, steps: number, pulses: number, rotation: number, density: number, tension: number, secondarySteps: number, secondaryPulses: number, secondaryRotation: number): void;
    setDirectHarmonyTension(tension: number): void;
    setDirectHarmonyValence(valence: number): void;
    setDirectMelodySmoothness(smoothness: number): void;
    setDirectVoicingDensity(density: number): void;
    setDirectVoicingTension(tension: number): void;
    setChannelMuted(channel: number, muted: boolean): void;
    setChannelRouting(channel: number, routing: number): void;
    setChannelGain(channel: number, gain: number): void;
    subscribe(callback: (state: EngineState) => void): () => void;
    getState(): EngineState | null;
}
