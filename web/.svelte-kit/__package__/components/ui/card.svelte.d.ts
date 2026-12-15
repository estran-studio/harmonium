declare const Card: import("svelte").Component<{
    class: any;
    children: any;
    title?: any;
    description?: any;
}, {}, "">;
type Card = ReturnType<typeof Card>;
export default Card;
