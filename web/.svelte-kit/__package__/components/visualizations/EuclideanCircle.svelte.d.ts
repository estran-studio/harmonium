declare const EuclideanCircle: import("svelte").Component<{
    steps?: number;
    pulses?: number;
    rotation?: number;
    color?: string;
    label?: string;
    currentStep?: number;
    radius?: number;
    externalPattern?: boolean[] | null;
}, {}, "">;
type EuclideanCircle = ReturnType<typeof EuclideanCircle>;
export default EuclideanCircle;
