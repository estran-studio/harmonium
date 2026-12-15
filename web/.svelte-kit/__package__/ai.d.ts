export declare const aiStatus: import("svelte/store").Writable<"idle" | "loading" | "ready" | "error">;
export declare const aiError: import("svelte/store").Writable<string | null>;
export interface EngineParams {
    arousal: number;
    valence: number;
    tension: number;
    density: number;
    smoothness: number;
}
export type Glossary = Record<string, number>;
export declare function glossaryToString(glossary: Glossary): string;
export declare class AIController {
    private worker;
    isReady: boolean;
    private pendingRequests;
    private requestId;
    init(): Promise<void>;
    /**
     * Analyse le texte et retourne les paramètres moteur suggérés
     * La logique est maintenant gérée par le Web Worker.
     */
    predictParameters(input: string | Glossary): Promise<EngineParams | null>;
}
export declare const ai: AIController;
