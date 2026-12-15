import type { AudioBackendType } from './types';
import { BaseBridge } from './base-bridge';
declare global {
    interface Window {
        ipc?: {
            postMessage(message: string): void;
        };
        sendToPlugin?: (msg: unknown) => void;
        onPluginMessage?: (msg: unknown) => void;
    }
}
export declare class VstBridge extends BaseBridge {
    private connected;
    private previousOnPluginMessage;
    constructor();
    connect(): Promise<void>;
    getAvailableBackends(): AudioBackendType[];
    disconnect(): void;
    isConnected(): boolean;
    /**
     * Send command to VST plugin via IPC message passing.
     */
    protected sendCommand(method: string, ...args: unknown[]): void;
    setAllRhythmParams(mode: number, steps: number, pulses: number, rotation: number, density: number, tension: number, secondarySteps: number, secondaryPulses: number, secondaryRotation: number): void;
    private handleMessage;
    private postMessage;
}
