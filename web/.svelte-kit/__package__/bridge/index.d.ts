export * from './types';
export { WasmBridge } from './wasm-bridge';
export { VstBridge } from './vst-bridge';
import type { HarmoniumBridge } from './types';
/**
 * Detect if we're running inside a VST webview
 * nih-plug-webview provides window.ipc
 */
export declare function isVstMode(): boolean;
/**
 * Create the appropriate bridge based on the runtime environment
 */
export declare function createBridge(mode?: 'wasm' | 'vst'): HarmoniumBridge;
/**
 * Create a bridge and automatically connect
 */
export declare function createAndConnectBridge(mode?: 'wasm' | 'vst', sf2Data?: Uint8Array): Promise<HarmoniumBridge>;
