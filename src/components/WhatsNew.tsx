import { Sparkles } from "lucide-react";
import { notesSince } from "../lib/changelog";
import { useStore } from "../lib/store";

/** Zeigt nach einem Update einmalig, was neu ist. */
export function WhatsNew() {
  const open = useStore((s) => s.whatsNewOpen);
  const close = useStore((s) => s.closeWhatsNew);
  const env = useStore((s) => s.env);
  const language = useStore((s) => s.language);
  const t = useStore((s) => s.t);
  if (!open || !env) return null;
  // lastSeenVersion ist schon auf die neue Version gesetzt – deshalb alles bis zur aktuellen
  // Version zeigen, aber höchstens die letzten drei Ausgaben.
  const notes = notesSince(null, env.version).slice(0, 3);

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="news-title">
      <div className="modal modal--wide">
        <div className="modal__icon"><Sparkles size={28} /></div>
        <h2 id="news-title">{t("whatsNew.title", { version: env.version })}</h2>
        {notes.map((n, i) => (
          <section key={n.version} className="news">
            {i > 0 && <h4 className="muted">{n.version}</h4>}
            <ul>
              {(language === "de" ? n.de : n.en).map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
          </section>
        ))}
        <div className="modal__actions">
          <button className="btn btn--primary" onClick={close} autoFocus>{t("whatsNew.ok")}</button>
        </div>
      </div>
    </div>
  );
}
