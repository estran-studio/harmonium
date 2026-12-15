declare const ToggleGroup: import("svelte").Component<{
    value?: any;
    type?: "single" | "multiple";
    class: any;
    children: any;
} & Record<string, any>, {}, "value">;
type ToggleGroup = ReturnType<typeof ToggleGroup>;
export default ToggleGroup;
