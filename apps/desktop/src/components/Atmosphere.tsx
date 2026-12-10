import { useEffect, type ReactNode, type PointerEvent } from "react";
import { useApp } from "../store";

// Original implementations; visual references are documented in docs/DESIGN.md.
export function Atmosphere() {
  useEffect(() => {
    const update = () => {
      document.documentElement.dataset.hidden = String(document.hidden);
    };
    update();
    document.addEventListener("visibilitychange", update);
    return () => document.removeEventListener("visibilitychange", update);
  }, []);
  return (
    <div className="atmosphere" aria-hidden="true">
      <div className="aurora aurora-one" />
      <div className="aurora aurora-two" />
      <div className="horizon-grid" />
    </div>
  );
}

export function SpotlightCard({
  children,
  className = "",
}: {
  children: ReactNode;
  className?: string;
}) {
  const reduced = useApp((s) => s.settings.reduced_motion);
  const track = (event: PointerEvent<HTMLElement>) => {
    if (
      reduced ||
      event.pointerType === "touch" ||
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches
    )
      return;
    const element = event.currentTarget;
    const bounds = element.getBoundingClientRect();
    element.style.setProperty("--spot-x", `${event.clientX - bounds.left}px`);
    element.style.setProperty("--spot-y", `${event.clientY - bounds.top}px`);
  };
  return (
    <section
      className={`card spotlight-card ${className}`}
      onPointerMove={track}
    >
      {children}
    </section>
  );
}

export function Reactor() {
  return (
    <div className="reactor" aria-hidden="true">
      <div className="reactor-halo" />
      <div className="reactor-orbit orbit-a" />
      <div className="reactor-orbit orbit-b" />
      <svg viewBox="0 0 180 180" className="reactor-ticks">
        <circle cx="90" cy="90" r="78" />
      </svg>
      <div className="reactor-core">
        <svg viewBox="0 0 64 64">
          <path d="M10 48 31 11l22 37H40l-8-14-8 14Z" />
          <path className="reactor-pulse" d="M6 32h14l6-10 10 26 7-16h15" />
        </svg>
      </div>
      <span className="reactor-satellite" />
    </div>
  );
}
