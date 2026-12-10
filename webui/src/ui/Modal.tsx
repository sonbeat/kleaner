// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, type ReactNode } from "react";

export default function Modal({
  onClose,
  children,
  wide = false,
}: {
  onClose?: () => void;
  children: ReactNode;
  wide?: boolean;
}) {
  useEffect(() => {
    if (!onClose) return;
    const k = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    document.addEventListener("keydown", k);
    return () => document.removeEventListener("keydown", k);
  }, [onClose]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-[var(--overlay)] px-6 backdrop-blur-[2px]"
      onClick={onClose}
    >
      <div
        role="dialog"
        aria-modal
        onClick={(e) => e.stopPropagation()}
        className={`rise flex max-h-[85vh] w-full flex-col rounded-3xl border border-ink/8 bg-surface p-6 shadow-[var(--shadow-modal)] ${
          wide ? "max-w-2xl" : "max-w-md"
        }`}
      >
        {children}
      </div>
    </div>
  );
}
