import type { AudioBackendType } from './types';
import { BaseBridge } from './base-bridge';
export declare class WasmBridge extends BaseBridge {
    private handle;
    private animationId;
    private _isEmotionMode;
    private _currentBackend;
    private _availableBackends;
    constructor();
    connect(sf2Data?: Uint8Array, backend?: AudioBackendType): Promise<void>;
    getAvailableBackends(): AudioBackendType[];
    disconnect(): void;
    isConnected(): boolean;
    /**
     * Send command to WASM by calling the appropriate method on the Handle.
     */
    protected sendCommand(method: string, ...args: unknown[]): void;
    private startPolling;
    private arraysEqual;
    private collectState;
    useEmotionMode(): void;
    useDirectMode(): void;
    setChannelGain(channel: number, gain: number): void;
    addSoundFont(bankId: number, data: Uint8Array): void;
    setAllRhythmParams(mode: number, steps: number, pulses: number, rotation: number, density: number, tension: number, secondarySteps: number, secondaryPulses: number, secondaryRotation: number): void;
}
