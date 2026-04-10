import type { ReactElement, ReactNode } from "react";

export type FontSize = "caption" | "body" | "title";

export interface ViewStyle {
  background?: string;
  foreground?: string;
  padding?: number;
  minHeight?: number;
  fontSize?: FontSize;
}

export interface ViewProps {
  style?: ViewStyle;
  children?: ReactNode;
}

export interface TextProps {
  style?: ViewStyle;
  children: ReactNode;
}

export interface InvokeAction {
  __vitauriAction: "invoke";
  command: string;
  payload: Record<string, unknown>;
}

export interface ButtonProps {
  style?: ViewStyle;
  label?: string;
  command?: string;
  payload?: Record<string, unknown>;
  onPress?: InvokeAction;
  children?: ReactNode;
}

export function View(props: ViewProps): ReactElement;
export function Text(props: TextProps): ReactElement;
export function Button(props: ButtonProps): ReactElement;
export function invoke(command: string, payload?: Record<string, unknown>): InvokeAction;