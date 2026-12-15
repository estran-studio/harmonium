declare const SheetMusic: import("svelte").Component<{
    barNumber?: number;
    timeSignature?: Record<string, any>;
    pattern?: boolean[];
}, {}, "">;
type SheetMusic = ReturnType<typeof SheetMusic>;
export default SheetMusic;
