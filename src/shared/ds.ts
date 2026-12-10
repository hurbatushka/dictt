import type {
  AnchorHTMLAttributes,
  ButtonHTMLAttributes,
  ComponentType,
  CSSProperties,
  HTMLAttributes,
  InputHTMLAttributes,
  ReactNode,
} from "react";

type Kids = { children?: ReactNode; className?: string };
type Tone = "accent" | "success" | "neutral" | "danger" | "info" | "warning";

type TabItem<T extends string> = { value: T; label: ReactNode };
type TabsProps<T extends string> = {
  items: TabItem<T>[];
  value: T;
  onValueChange: (v: T) => void;
  variant?: "underline" | "segmented" | "pills";
  size?: "sm" | "md";
  "aria-label"?: string;
  className?: string;
};

type ButtonProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, "children"> & {
  variant?: "danger" | "outline" | "primary" | "secondary" | "ghost" | "quiet";
  size?: "xs" | "sm" | "md" | "lg" | "xl";
  press?: boolean;
  loading?: boolean;
  fullWidth?: boolean;
  iconStart?: ReactNode;
  iconEnd?: ReactNode;
  children?: ReactNode;
};

type ListTrack = {
  listProps: HTMLAttributes<HTMLElement>;
  trackProps: HTMLAttributes<HTMLElement> & { style: CSSProperties };
};

type Direcby = {
  Root: ComponentType<{ accent?: string; style?: CSSProperties } & Kids>;
  Sidebar: ComponentType<{
    head?: ReactNode;
    foot?: ReactNode;
    children?: ReactNode;
    "aria-label"?: string;
    collapsed?: boolean;
    onCollapsedChange?: (collapsed: boolean) => void;
  }>;
  SideGroup: ComponentType<{ title?: ReactNode; actions?: ReactNode; children?: ReactNode }>;
  SideItem: ComponentType<
    {
      label: ReactNode;
      icon?: ReactNode;
      tone?: string;
      end?: ReactNode;
      active?: boolean;
    } & Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "children">
  >;
  Tabs: <T extends string>(p: TabsProps<T>) => ReactNode;
  Switch: ComponentType<{
    checked: boolean;
    onCheckedChange: (v: boolean) => void;
    "aria-label"?: string;
  }>;
  Slider: ComponentType<{
    value: number;
    onValueChange: (v: number) => void;
    min: number;
    max: number;
    step: number;
    label?: ReactNode;
    format?: (n: number) => string;
    hideValue?: boolean;
    disabled?: boolean;
  }>;
  Input: ComponentType<
    { size?: "sm" | "md" | "lg"; icon?: ReactNode; end?: ReactNode; invalid?: boolean } & Omit<
      InputHTMLAttributes<HTMLInputElement>,
      "size"
    >
  >;
  Button: ComponentType<ButtonProps>;
  IconButton: ComponentType<
    Omit<ButtonProps, "children"> & { icon: ReactNode; label: string; round?: boolean }
  >;
  Chip: ComponentType<
    Omit<ButtonHTMLAttributes<HTMLButtonElement>, "children"> & {
      variant?: "fill" | "filter";
      size?: "sm" | "md" | "lg";
      selected?: boolean;
      chevron?: boolean;
      icon?: ReactNode;
      children?: ReactNode;
    }
  >;
  Badge: ComponentType<{ tone?: Tone; look?: "solid" | "soft" | "outline" } & Kids>;
  Text: ComponentType<
    {
      as?: keyof HTMLElementTagNameMap;
      size?: "xs" | "sm" | "md" | "lg";
      tone?: 1 | 2 | 3;
      weight?: "regular" | "medium" | "semibold" | "bold";
    } & Kids &
      Omit<HTMLAttributes<HTMLElement>, "children">
  >;
  Display: ComponentType<
    { as?: "h1" | "h2" | "h3"; size?: "xs" | "sm" | "md" | "lg" | "xl" } & Kids
  >;
  MonoLabel: ComponentType<Kids>;
  Notice: ComponentType<{
    icon?: ReactNode;
    title: ReactNode;
    description?: ReactNode;
    action?: ReactNode;
    className?: string;
  }>;
  Progress: ComponentType<{
    value?: number;
    size?: "sm" | "md";
    label?: ReactNode;
    showValue?: boolean;
  }>;
  useListTrack: (selector: string) => ListTrack;
  IconInfo: ComponentType;
  IconTrash: ComponentType;
  IconSliders: ComponentType;
  IconWand: ComponentType;
  IconScreen: ComponentType;
  IconPencil: ComponentType;
  IconClock: ComponentType;
  IconSearch: ComponentType;
  IconCopy: ComponentType;
};

declare global {
  interface Window {
    Direcby: Direcby;
  }
}

// Читается после загрузки bundle.js (см. src/main.tsx).
const D = window.Direcby;

export const {
  Root,
  Sidebar,
  SideGroup,
  SideItem,
  Tabs,
  Switch,
  Slider,
  Input,
  Button,
  IconButton,
  Chip,
  Badge,
  Text,
  Display,
  MonoLabel,
  Notice,
  Progress,
  useListTrack,
  IconInfo,
  IconTrash,
  IconSliders,
  IconWand,
  IconScreen,
  IconPencil,
  IconClock,
  IconSearch,
  IconCopy,
} = D;
