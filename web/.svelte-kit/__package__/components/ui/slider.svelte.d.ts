declare const Slider: import("svelte").Component<{
    value?: number;
    min?: number;
    max?: number;
    step?: number;
    label?: any;
    class?: any;
    onValueChange: any;
    onValueCommit: any;
} & Record<string, any>, {}, "value">;
type Slider = ReturnType<typeof Slider>;
export default Slider;
