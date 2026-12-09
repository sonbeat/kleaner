import { useState, type ReactNode } from "react";
import { Warning } from "@phosphor-icons/react";
import Button from "./Button";
import Modal from "./Modal";

type Opts = { title: string; body?: ReactNode; ok?: string; danger?: boolean };
type Open = Opts & { done: (v: boolean) => void };

let show: (o: Open | null) => void = () => {};

export function confirmAction(o: Opts) {
  return new Promise<boolean>((done) => show({ ...o, done }));
}

export function ConfirmHost() {
  const [o, setO] = useState<Open | null>(null);
  show = setO;
  if (!o) return null;
  const close = (v: boolean) => {
    setO(null);
    o.done(v);
  };
  return (
    <Modal onClose={() => close(false)}>
      <div className="flex items-start gap-3">
        {o.danger && <Warning size={26} weight="fill" className="mt-0.5 shrink-0 text-red-400" />}
        <h2 className="text-lg font-semibold tracking-tight">{o.title}</h2>
      </div>
      {o.body && <div className="mt-4 min-h-0 overflow-y-auto">{o.body}</div>}
      <div className="mt-6 flex justify-end gap-2">
        <Button variant="ghost" onClick={() => close(false)}>
          Huỷ
        </Button>
        <Button variant={o.danger ? "danger" : "primary"} onClick={() => close(true)} autoFocus>
          {o.ok ?? "Đồng ý"}
        </Button>
      </div>
    </Modal>
  );
}
