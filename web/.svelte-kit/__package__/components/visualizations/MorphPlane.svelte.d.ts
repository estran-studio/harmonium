declare const MorphPlane: import("svelte").Component<{
    title?: string;
    xAxisLabel?: string;
    yAxisLabel?: string;
    xMin?: number;
    xMax?: number;
    yMin?: number;
    yMax?: number;
    points?: Array<{
        id: string;
        x: number;
        y: number;
        label?: string;
        color?: string;
        editable?: boolean;
        size?: number;
    }>;
    onPointChange?: (id: string, x: number, y: number) => void;
}, {}, "">;
type MorphPlane = ReturnType<typeof MorphPlane>;
export default MorphPlane;
