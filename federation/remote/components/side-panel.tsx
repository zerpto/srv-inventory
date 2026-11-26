"use client";

import { XMarkIcon } from "@heroicons/react/20/solid";
import clsx from "clsx";
import { useEffect, useRef, useState } from "react";
import { useHost } from "../host";

/** Panels currently mounted in this tab; see `slideIn` in `SidePanel`. */
let openPanels = 0;

const WIDTH_KEY = "zerpto.side-panel-width";
const WIDTH_VAR = "--side-panel-width";
/** Limits: at least 22rem, at most half the window up to a ceiling of 80rem (see `--side-panel-w` in globals.css). */
const MIN_REM = 22;
const MAX_REM = 80;
const MAX_FRACTION = 0.5;
const DEFAULT_REM = 28;
const KEY_STEP = 24;

function remPx() {
  return parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
}

/** The limits in pixels for the current window. */
function limits() {
  const rem = remPx();
  return {
    min: MIN_REM * rem,
    max: Math.max(MIN_REM * rem, Math.min(MAX_REM * rem, window.innerWidth * MAX_FRACTION)),
  };
}

function clampWidth(px: number) {
  const { min, max } = limits();
  return Math.min(max, Math.max(min, px));
}

/** Applies a width to the page (panel and list both follow the CSS variable). */
function applyWidth(px: number) {
  document.documentElement.style.setProperty(WIDTH_VAR, `${Math.round(px)}px`);
}

function saveWidth(px: number) {
  try {
    localStorage.setItem(WIDTH_KEY, String(Math.round(px)));
  } catch {
    // Storage blocked: the width still applies for this page view.
  }
}

function savedWidth() {
  try {
    const value = Number(localStorage.getItem(WIDTH_KEY));
    return Number.isFinite(value) && value > 0 ? value : null;
  } catch {
    return null;
  }
}

/**
 * Lays out a list page with an optional detail panel on the right: while it is open the list keeps
 * its own space and stays usable. Ported from the web app; the panel's width variables
 * (`--side-panel-width`, `--side-panel-w`) and its animations come from the host.
 */
export function SidePanelLayout({
  children,
  panel,
}: {
  children: React.ReactNode;
  panel: React.ReactNode;
}) {
  return (
    <div className="transition-[padding] duration-200 has-[[data-side-panel]]:lg:pr-(--side-panel-w) [html[data-panel-resizing]_&]:transition-none">
      {children}
      {panel}
    </div>
  );
}

/**
 * Full-height detail panel that slides in from the right. Shown on the record's own URL: reload or
 * share it and the list shows with the panel open. `closeHref` is the list the panel sits on. Give
 * it a `key` per record.
 */
export function SidePanel({
  children,
  closeHref,
}: {
  children: React.ReactNode;
  closeHref: string;
}) {
  const { t, search, navigate } = useHost();
  const [closing, setClosing] = useState(false);
  const panelRef = useRef<HTMLElement>(null);
  const handleRef = useRef<HTMLDivElement>(null);
  // Switching records remounts the panel (its `key` changed). Only slide in when no panel is
  // on screen yet; otherwise the new content simply replaces the old one in place.
  const [slideIn] = useState(() => openPanels === 0);
  useEffect(() => {
    openPanels += 1;
    // The old panel unmounts after the new one rendered, so release it a moment later.
    return () => {
      window.setTimeout(() => {
        openPanels -= 1;
      }, 100);
    };
  }, []);

  function close() {
    if (closing) return;
    setClosing(true);
    // Let the slide-out finish before the route (and the panel) goes away.
    // The list keeps its search and filters (?status=) while a record is open, and after closing.
    window.setTimeout(() => navigate(`${closeHref}${search}`), 160);
  }

  // The handle announces the panel's current width, read from the element itself.
  function syncAria() {
    const px = panelRef.current?.getBoundingClientRect().width;
    if (px) handleRef.current?.setAttribute("aria-valuenow", String(Math.round(px)));
    handleRef.current?.setAttribute("aria-valuemax", String(Math.round(limits().max)));
  }

  // Restore the width chosen last time (the panel renders at the default until then).
  useEffect(() => {
    const saved = savedWidth();
    if (saved) applyWidth(clampWidth(saved));
    syncAria();
  }, []);

  function commit(px: number) {
    const next = clampWidth(px);
    applyWidth(next);
    saveWidth(next);
    syncAria();
  }

  function startResize(event: React.PointerEvent<HTMLDivElement>) {
    event.preventDefault();
    const handle = event.currentTarget;
    handle.setPointerCapture(event.pointerId);
    const root = document.documentElement;
    root.dataset.panelResizing = "";
    document.body.style.cursor = "col-resize";
    document.body.style.userSelect = "none";
    let latest = clampWidth(window.innerWidth - event.clientX);

    function onMove(move: PointerEvent) {
      latest = clampWidth(window.innerWidth - move.clientX);
      applyWidth(latest);
    }
    function onEnd() {
      handle.removeEventListener("pointermove", onMove);
      handle.removeEventListener("pointerup", onEnd);
      handle.removeEventListener("pointercancel", onEnd);
      delete root.dataset.panelResizing;
      document.body.style.cursor = "";
      document.body.style.userSelect = "";
      commit(latest);
    }
    handle.addEventListener("pointermove", onMove);
    handle.addEventListener("pointerup", onEnd);
    handle.addEventListener("pointercancel", onEnd);
  }

  function onHandleKeyDown(event: React.KeyboardEvent<HTMLDivElement>) {
    const current =
      panelRef.current?.getBoundingClientRect().width ?? clampWidth(DEFAULT_REM * remPx());
    const { min, max } = limits();
    if (event.key === "ArrowLeft") commit(current + KEY_STEP);
    else if (event.key === "ArrowRight") commit(current - KEY_STEP);
    else if (event.key === "Home") commit(min);
    else if (event.key === "End") commit(max);
    else return;
    event.preventDefault();
  }

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      // Dialogs opened from the panel (archive confirm) handle Escape themselves.
      if (event.key === "Escape" && !document.querySelector("[role='dialog']")) close();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  return (
    <aside
      ref={panelRef}
      data-side-panel
      aria-label={t.common.details}
      className={clsx(
        "fixed inset-y-0 right-0 z-40 flex w-full flex-col border-l border-zinc-200 bg-white shadow-xl [--shell-rail:0px] sm:w-(--side-panel-w) dark:border-white/10 dark:bg-zinc-950",
        closing ? "animate-panel-out" : slideIn && "animate-panel-in",
      )}
    >
      {/* Drag the left edge to resize; double-click resets. Wide screens only (the panel is full width below `sm`). */}
      <div
        ref={handleRef}
        role="separator"
        aria-orientation="vertical"
        aria-label={t.common.resizePanel}
        aria-valuemin={MIN_REM * 16}
        tabIndex={0}
        onPointerDown={startResize}
        onKeyDown={onHandleKeyDown}
        onDoubleClick={() => commit(DEFAULT_REM * remPx())}
        className="hover:bg-brand-500/30 focus-visible:bg-brand-500/40 active:bg-brand-500/40 absolute inset-y-0 -left-1 z-10 hidden w-2 cursor-col-resize touch-none transition-colors focus-visible:outline-none sm:block"
      />
      <div className="flex shrink-0 items-center justify-end gap-1 border-b border-zinc-200 px-2 py-1.5 dark:border-white/10">
        <button
          type="button"
          onClick={close}
          aria-label={t.common.close}
          className="focus-visible:outline-brand-600 grid size-8 place-items-center rounded-md text-zinc-500 hover:bg-zinc-100 hover:text-zinc-900 focus-visible:outline-2 dark:text-zinc-400 dark:hover:bg-white/10 dark:hover:text-white"
        >
          <XMarkIcon aria-hidden="true" className="size-5" />
        </button>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto p-4">{children}</div>
    </aside>
  );
}
