declare const Input: import("svelte").Component<{
    value?: any;
    class?: any;
    type?: string;
} & Record<string, any>, {}, "value">;
type Input = ReturnType<typeof Input>;
export default Input;
