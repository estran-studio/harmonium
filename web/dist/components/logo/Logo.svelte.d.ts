type LogoVariant = "dark" | "light" | "mono";
type LogoSize = "xs" | "sm" | "md" | "lg" | "xl";
interface Props {
    variant?: LogoVariant;
    size?: LogoSize;
    class?: string;
}
declare const Logo: import("svelte").Component<Props, {}, "">;
type Logo = ReturnType<typeof Logo>;
export default Logo;
