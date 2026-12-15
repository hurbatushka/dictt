import type { ReactNode } from "react";
import { IconInfo } from "./ds";
import "./callout.css";

/**
 * Пояснение внутри страницы: плоская плашка со скруглением, иконкой слева и текстом в несколько строк.
 * Для всплывающих сообщений (баннер обновления) остаётся Notice.
 */
export function Callout({
  tone = "info",
  title,
  children,
  action,
  className,
}: {
  /** warn — стоит обратить внимание, info — просто пояснение */
  tone?: "info" | "warn";
  title: ReactNode;
  children?: ReactNode;
  action?: ReactNode;
  className?: string;
}) {
  return (
    <div className={`callout${className ? ` ${className}` : ""}`} data-tone={tone} role="note">
      <span className="callout__icon" aria-hidden="true">
        <IconInfo />
      </span>
      <div className="callout__body">
        <span className="callout__title">{title}</span>
        {children && <span className="callout__text">{children}</span>}
        {action && <div className="callout__action">{action}</div>}
      </div>
    </div>
  );
}
