import { useEffect, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent, type RefObject } from "react";
import { useQueryClient } from "@tanstack/react-query";

import { errorMessage, useAction, useApi, useOverview } from "../api/context";
import type { CodeCopy } from "../api/codeTypes";
import type { FileDiff, Task } from "../api/types";
import { ContextMenu, pointFor, type MenuPoint } from "../components/ui/ContextMenu";
import { Button, ConfirmButton } from "../components/ui/Button";
import { EmptyState } from "../components/ui/EmptyState";
import { MenuButton, type MenuItem } from "../components/ui/Menu";
import { useProjectActions } from "../components/projects";
import { useToast } from "../components/ui/Toast";
import { codeKeys, useFileNavigator } from "../files/navigator";
import { useT, type MessageKey } from "../i18n";
import { diffKey, useTaskDiff, useTaskEvents } from "../tasks/hooks";
import { isOpen, pendingCard } from "../tasks/timeline";
import { AcceptSheet, useAcceptedToast } from "../screens/workspace/AcceptSheet";
import { DiffView, type DiffLayout } from "../screens/workspace/DiffView";
import { useLastLook } from "../screens/workspace/reviewed";
import { ShipPanel } from "../screens/workspace/ship/ShipPanel";
import { useFolderStatus } from "../screens/workspace/ship/useShip";
import { useSuggestions } from "../screens/workspace/Suggestions";
import { fillComposer } from "../screens/workspace/composerBridge";
import { pressPanelShortcut } from "../components/palette/codeCommands";
import { useReviewComments } from "./comments";
import { forgetDismissed, LineWarnings, RulesBar, useRuleCheck } from "./rules";
import { HistoryDialog } from "./HistoryDialog";
import { PencilIcon } from "../code/icons";
import { CommentIcon, DisclosureIcon, ExternalIcon, FileIcon, SplitIcon, UnifiedIcon } from "./icons";
import "../styles/reviewer.css";

const NO_FILES: FileDiff[] = [];

/** Narrower than this, the side-by-side view would squeeze the code: unified only. */
const SPLIT_MIN_WIDTH = 720;
const LAYOUT_KEY = "hedy.review.layout";

const STATUS: Record<FileDiff["status"], { letter: string; label: MessageKey }> = {
  added: { letter: "A", label: "reviewer.status.added" },
  modified: { letter: "M", label: "reviewer.status.modified" },
  deleted: { letter: "D", label: "reviewer.status.deleted" },
  renamed: { letter: "R", label: "reviewer.status.renamed" },
};

/** The width of an element as it resizes; `null` where it cannot be measured (tests). */
function useWidth(ref: RefObject<HTMLElement | null>): number | null {
  const [width, setWidth] = useState<number | null>(null);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(([entry]) => entry && setWidth(entry.contentRect.width));
    observer.observe(el);
    return () => observer.disconnect();
  }, [ref]);
  return width;
}

function useLayoutChoice(): [DiffLayout, (layout: DiffLayout) => void] {
  const [layout, setLayout] = useState<DiffLayout>(() => {
    try {
      return localStorage.getItem(LAYOUT_KEY) === "split" ? "split" : "unified";
    } catch {
      return "unified";
    }
  });
  return [
    layout,
    (next) => {
      setLayout(next);
      try {
        localStorage.setItem(LAYOUT_KEY, next);
      } catch {
        // Remembering the view is only a convenience.
      }
    },
  ];
}

/** No worktree: a question or research never gets one; a project task gets it once the agent starts. */
function NoWorktree({ task }: { task: Task }) {
  const t = useT();
  const events = useTaskEvents(task.mode === "project" ? task.id : null);
  if (task.mode !== "project") return <p className="empty">{t("workspace.changes.noWorkspace")}</p>;
  if (!isOpen(task) || task.status === "review" || task.status === "failed") {
    return <p className="empty">{t("workspace.changes.noneMade")}</p>;
  }
  const planWaits = pendingCard(events.data ?? []) === "plan";
  return <p className="empty">{planWaits ? t("workspace.changes.afterPlan") : t("workspace.changes.notYet")}</p>;
}

/**
 * Cambios with no task open: the folder's own uncommitted changes, when it
 * has some (the status bar's count leads here), with where to see them and
 * a review as a new task (only where the agent reads the folder itself).
 */
function FolderChanges({ project }: { project: string }) {
  const t = useT();
  const overview = useOverview();
  const folder = useFolderStatus(project);
  const info = overview.data?.projects.find((p) => p.path === project);
  const provider = overview.data?.accounts.find((a) => a.id === info?.account)?.provider;
  const reviewLabel = t("composer.suggest.review");
  const review = useSuggestions(project, provider).find((s) => s.label === reviewLabel);
  const n = folder.data?.changes ?? 0;
  if (n === 0) return <p className="empty">{t("workspace.changes.noTask")}</p>;
  return (
    <div className="changes-folder">
      <p>{t(n === 1 ? "workspace.changes.folderOne" : "workspace.changes.folder", { n })}</p>
      <p className="muted small">{t("workspace.changes.folderHint")}</p>
      <div className="actions">
        {review && (
          <Button variant="primary" onClick={() => fillComposer(review)}>
            {review.label}
          </Button>
        )}
        <Button onClick={() => pressPanelShortcut("E")}>{t("workspace.changes.seeFiles")}</Button>
      </div>
    </div>
  );
}

/** `facturas/` muted, `impuestos.py` in full: the name is what you scan for. */
function PathLabel({ path, nameOnly = false }: { path: string; nameOnly?: boolean }) {
  const cut = path.lastIndexOf("/") + 1;
  return (
    <span className="rv-path" title={path}>
      {cut > 0 && !nameOnly && <span className="rv-path__dir">{path.slice(0, cut)}</span>}
      {cut > 0 && nameOnly && <span className="sr-only">{path.slice(0, cut)}</span>}
      <span className="rv-path__name">{path.slice(cut)}</span>
    </span>
  );
}

function StatusLetter({ status }: { status: FileDiff["status"] }) {
  const t = useT();
  const s = STATUS[status];
  return (
    <span className={`rv-status rv-status--${status}`} title={t(s.label)} aria-hidden>
      {s.letter}
    </span>
  );
}

/** Generated or very big files start folded: their diff is rarely read. */
const GENERATED = /(^|\/)(package-lock\.json|pnpm-lock\.yaml|yarn\.lock|Cargo\.lock|bun\.lockb?|poetry\.lock|composer\.lock|go\.sum)$|\.min\.(js|css)$|\.snap$/;
const BIG_FILE = 400;

/**
 * The Revisión tab: a task's changes reviewed like a pull request with the AI
 * on the other side. Every changed file one after another (the list beside
 * them jumps to one), each change with its own "Deshacer", comments on lines,
 * what changed since you last answered the AI, and the decision in a bar
 * always in reach: send the comments, or accept (or discard) what is left.
 */
export function Changes({ project, task }: { project: string; task: Task | null }) {
  const api = useApi();
  const t = useT();
  const toast = useToast();
  const nav = useFileNavigator();
  const client = useQueryClient();
  const review = useReviewComments();
  const actions = useProjectActions();
  const editable = !!task?.workspace && isOpen(task);
  const diff = useTaskDiff(task?.id ?? null, editable);
  const [localSelected, setLocalSelected] = useState<string | null>(null);
  const [reviewing, setReviewing] = useState(false);
  const [preview, setPreview] = useState(false);
  const [history, setHistory] = useState<string | null>(null);
  const [menu, setMenu] = useState<{ at: MenuPoint; file: FileDiff } | null>(null);
  const [onlyNew, setOnlyNew] = useState(true);
  // Folds the user chose, by file; the rest follow `foldedAtFirst`.
  const [folds, setFolds] = useState<{ task: string; paths: Map<string, boolean> }>({ task: "", paths: new Map() });
  const accepted = useAcceptedToast(task);
  const look = useLastLook(task?.id ?? "");
  const fileButtons = useRef(new Map<string, HTMLButtonElement>());
  const fileBlocks = useRef(new Map<string, HTMLElement>());
  const root = useRef<HTMLDivElement>(null);
  const width = useWidth(root);
  const [layoutChoice, setLayout] = useLayoutChoice();
  const splitFits = width === null || width >= SPLIT_MIN_WIDTH;
  const layout: DiffLayout = layoutChoice === "split" && splitFits ? "split" : "unified";
  const taskId = task?.id ?? "";
  const copy = useMemo<CodeCopy>(() => ({ kind: "task", task: taskId }), [taskId]);
  const rules = useRuleCheck(editable ? task : null, diff.data ?? NO_FILES);
  const closedTask = task && !isOpen(task) ? task.id : null;
  useEffect(() => {
    if (closedTask) forgetDismissed(closedTask);
  }, [closedTask]);
  // The agent changed files: what the code views cached for this copy is stale.
  const updatedAt = diff.dataUpdatedAt;
  const seen = useRef(updatedAt);
  useEffect(() => {
    if (seen.current === updatedAt) return;
    seen.current = updatedAt;
    void client.invalidateQueries({ queryKey: codeKeys.copy(copy) });
  }, [updatedAt, client, copy]);
  // `selectFile` from elsewhere (the explorer's "Ver cambios", a diff link): show it.
  const selectSeq = review.selectSeq;
  useEffect(() => {
    if (selectSeq === 0) return;
    const path = review.selectedFile;
    if (!path) return;
    fileButtons.current.get(path)?.scrollIntoView?.({ block: "nearest" });
    if (review.selectedLine === null) fileBlocks.current.get(path)?.scrollIntoView?.({ block: "start" });
    // Only a new request scrolls; the rest of the store changes often.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selectSeq]);
  // Both change the project's branch: its commits and uncommitted files.
  const changed = [
    ["commits", project],
    ["status", project],
  ];
  const discard = useAction((a, id: string) => a.discardTask(id), { invalidate: changed });
  const revert = useAction(
    (a, change: { path: string; hunk: string | null }) => a.revertTaskChange(taskId, change.path, change.hunk),
    {
      invalidate: [],
      onSuccess: (files, change) => {
        client.setQueryData(diffKey(taskId), files);
        toast.info(change.hunk ? t("reviewer.reverted") : t("reviewer.fileReverted", { path: change.path }));
      },
    },
  );

  if (!task) return <FolderChanges project={project} />;
  if (!task.workspace) return <NoWorktree task={task} />;
  if (!isOpen(task)) {
    const branch = task.workspace.baseBranch;
    return (
      <div className="changes">
        <p className="empty">
          {task.status === "accepted"
            ? t(task.ship?.kept ? "ship.keptAccepted" : "workspace.changes.accepted")
            : t("workspace.changes.discarded")}
        </p>
        {task.status === "accepted" && <ShipPanel task={task} />}
        {task.status === "accepted" && task.merge && (
          <div className="undo-merge">
            <Button disabled={accepted.undo.isPending} onClick={() => accepted.undo.mutate(task.id)}>
              {t("review.undoMerge")}
            </Button>
            <p className="muted small">{t("review.undoHint", { branch })}</p>
          </div>
        )}
      </div>
    );
  }

  const all = diff.data ?? [];
  const newSince = all.filter((f) => look.changedSince(f) === true);
  // After you answered the AI: what it changed since, unless you ask for all.
  const sinceFilter = look.hasLook && newSince.length > 0 && newSince.length < all.length;
  const files = sinceFilter && onlyNew ? newSince : all;
  const selected = review.selectedFile ?? localSelected;
  const current = files.find((f) => f.path === selected) ?? files[0];
  const additions = all.reduce((n, f) => n + f.additions, 0);
  const deletions = all.reduce((n, f) => n + f.deletions, 0);
  const pending = review.pending;
  const sentCount = review.comments.length - pending.length;
  const running = task.status === "running";
  const userFolds = folds.task === taskId ? folds.paths : new Map<string, boolean>();
  const isFolded = (f: FileDiff) =>
    userFolds.get(f.path) ??
    (GENERATED.test(f.path) || f.additions + f.deletions > BIG_FILE || (sinceFilter && !onlyNew && look.changedSince(f) === false));
  const setFolded = (f: FileDiff, value: boolean) =>
    setFolds({ task: taskId, paths: new Map(userFolds).set(f.path, value) });

  function select(path: string, scroll = true) {
    setLocalSelected(path);
    review.selectFile(path);
    const file = files.find((f) => f.path === path);
    if (file && isFolded(file)) setFolded(file, false);
    if (scroll) fileBlocks.current.get(path)?.scrollIntoView?.({ block: "start" });
  }

  async function sendComments() {
    const ok = await review.sendToAi();
    if (!ok) return;
    setPreview(false);
    // The next round shows what the AI changes from here.
    look.remember(all);
    setOnlyNew(true);
  }

  // j / k move through the files, like in a code review.
  function onKeyDown(e: KeyboardEvent<HTMLDivElement>) {
    if (e.key !== "j" && e.key !== "k") return;
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const target = e.target as HTMLElement;
    // Nor from a dialog opened from here (its events bubble through the portal).
    if (target.closest("input, textarea, select, [contenteditable='true'], [role='dialog']")) return;
    if (files.length === 0) return;
    e.preventDefault();
    const index = current ? files.indexOf(current) : -1;
    const next = files[Math.min(files.length - 1, Math.max(0, index + (e.key === "j" ? 1 : -1)))];
    if (!next) return;
    select(next.path);
    fileButtons.current.get(next.path)?.focus();
  }

  const firstLine = (f: FileDiff) => f.hunks.flatMap((h) => h.lines).find((l) => l.kind !== "context")?.newLine ?? undefined;
  const fileMenu = (f: FileDiff): MenuItem[] => [
    {
      label: t("reviewer.file.open"),
      onSelect: () =>
        nav.open(
          f.status === "deleted"
            ? { copy, path: f.path, rev: "base", view: "file" }
            : { copy, path: f.path, line: firstLine(f), view: "file" },
        ),
    },
    {
      label: t("edit.here"),
      disabled: f.status === "deleted",
      onSelect: () => nav.open({ copy, path: f.path, line: firstLine(f), view: "file", edit: true }),
    },
    {
      label: t("common.openInVsCode"),
      disabled: f.status === "deleted",
      onSelect: () => void api.openFileInEditor(copy, f.path, firstLine(f)).catch((e: unknown) => toast.error(errorMessage(e, t))),
    },
    {
      label: t("reviewer.file.copyPath"),
      onSelect: () =>
        void navigator.clipboard
          ?.writeText(f.path)
          .then(() => toast.info(t("reviewer.file.pathCopied")))
          .catch(() => {}),
    },
    { label: t("reviewer.file.history"), onSelect: () => setHistory(f.path) },
    {
      label: t("reviewer.revertFile"),
      separatorBefore: true,
      disabled: running,
      onSelect: () => revert.mutate({ path: f.path, hunk: null }),
    },
  ];

  const pendingLabel = (n: number) => (n === 1 ? t("reviewer.pendingCountOne") : t("reviewer.pendingCount", { n }));
  const commentCount = (path: string) => pending.filter((c) => c.path === path).length;
  // Folders as headings in the list, files under them by name.
  const dirOf = (path: string) => path.slice(0, path.lastIndexOf("/") + 1);
  const sorted = [...files].sort((a, b) => a.path.localeCompare(b.path));

  return (
    <div className="review-host" ref={root}>
      <div className="changes review" onKeyDown={onKeyDown}>
        {diff.isError && (
          <EmptyState
            error
            title={t("reviewer.diffError")}
            text={errorMessage(diff.error, t)}
            onRetry={() => void diff.refetch()}
          />
        )}
        {all.length === 0 ? (
          // Changes that did not load are not "no changes".
          !diff.isError && (
            <p className="empty">{diff.isPending ? t("workspace.changes.loading") : t("workspace.changes.none")}</p>
          )
        ) : (
          <>
            <header className="rv-summary">
              <p className="rv-summary__counts">
                <span>{all.length === 1 ? t("reviewer.filesOne") : t("reviewer.files", { n: all.length })}</span>
                <span className="rv-summary__lines">
                  <span className="plus">+{additions}</span> <span className="minus">−{deletions}</span>
                </span>
                <span className="rv-summary__branch mono" title={t("reviewer.branchHint")}>
                  {task.workspace.branch} → {task.workspace.baseBranch}
                </span>
              </p>
              <div className="rv-summary__tools" role="toolbar" aria-label={t("reviewer.tools")}>
                <div className="rv-toggle" role="group" aria-label={t("reviewer.layout")}>
                  <button
                    type="button"
                    className="rv-icon-btn"
                    aria-pressed={layout === "unified"}
                    aria-label={t("reviewer.layout.unified")}
                    title={t("reviewer.layout.unified")}
                    onClick={() => setLayout("unified")}
                  >
                    <UnifiedIcon />
                  </button>
                  <button
                    type="button"
                    className="rv-icon-btn"
                    aria-pressed={layout === "split"}
                    aria-label={t("reviewer.layout.split")}
                    title={splitFits ? t("reviewer.layout.split") : t("reviewer.layout.splitNarrow")}
                    disabled={!splitFits}
                    onClick={() => setLayout("split")}
                  >
                    <SplitIcon />
                  </button>
                </div>
                <button
                  type="button"
                  className="rv-icon-btn"
                  aria-label={t("common.openInVsCode")}
                  title={t("common.openInVsCode")}
                  onClick={() => actions.openEditor({ path: task.workspace?.worktree ?? project })}
                >
                  <ExternalIcon />
                </button>
              </div>
            </header>
            {sinceFilter && (
              <div className="rv-since" role="status">
                <span>
                  {newSince.length === 1
                    ? t("reviewer.since.changedOne")
                    : t("reviewer.since.changed", { n: newSince.length })}
                </span>
                <div className="rv-since__toggle" role="group" aria-label={t("reviewer.since.label")}>
                  <button type="button" aria-pressed={onlyNew} onClick={() => setOnlyNew(true)}>
                    {t("reviewer.since.onlyNew")}
                  </button>
                  <button type="button" aria-pressed={!onlyNew} onClick={() => setOnlyNew(false)}>
                    {t("reviewer.since.all", { n: all.length })}
                  </button>
                </div>
              </div>
            )}
            <RulesBar task={task} copy={copy} project={project} rules={rules} onAddedAll={() => setPreview(true)} />
            <ul className="rv-files" aria-label={t("workspace.changes.files")} title={t("review.keys")}>
              {sorted.map((f, i) => {
                const notes = commentCount(f.path);
                const warned = rules.countFor(f.path);
                const warnedLabel = warned === 1 ? t("rules.badgeOne") : t("rules.badge", { n: warned });
                const dir = dirOf(f.path);
                const heading = dir && dir !== dirOf(sorted[i - 1]?.path ?? "") ? dir : null;
                return (
                  <li
                    key={f.path}
                    className={`rv-file${f === current ? " rv-file--current" : ""}`}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      // From the keyboard (the menu key) there is no pointer: open by the row.
                      const keyboard = e.clientX === 0 && e.clientY === 0;
                      setMenu({ at: keyboard ? pointFor(e.currentTarget) : { x: e.clientX, y: e.clientY }, file: f });
                    }}
                  >
                    {heading && (
                      <span className="rv-file__dir" aria-hidden>
                        {heading}
                      </span>
                    )}
                    <button
                      ref={(el) => {
                        if (el) fileButtons.current.set(f.path, el);
                        else fileButtons.current.delete(f.path);
                      }}
                      className="rv-file__main"
                      aria-current={f === current ? "true" : undefined}
                      onClick={() => select(f.path)}
                    >
                      <StatusLetter status={f.status} />
                      <PathLabel path={f.path} nameOnly />
                      <span className="sr-only">, {t(STATUS[f.status].label)}</span>
                      {notes > 0 && (
                        <span className="rv-file__notes" title={pendingLabel(notes)}>
                          <CommentIcon />
                          {notes}
                          <span className="sr-only"> {pendingLabel(notes)}</span>
                        </span>
                      )}
                      {warned > 0 && (
                        <span className="rv-file__rules" title={warnedLabel}>
                          <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
                            <path d="M8 2.5 14.5 13.5h-13z" />
                            <path d="M8 6.5v3M8 11.5v.01" />
                          </svg>
                          {warned}
                          <span className="sr-only"> {warnedLabel}</span>
                        </span>
                      )}
                      <span className="rv-file__stats">
                        <span className="plus">+{f.additions}</span> <span className="minus">−{f.deletions}</span>
                      </span>
                    </button>
                    <MenuButton
                      label={t("reviewer.file.more", { path: f.path })}
                      className="menu-button rv-file__more"
                      items={fileMenu(f)}
                    />
                  </li>
                );
              })}
            </ul>

            <div className="rv-stream">
              {files.map((f) => {
                const folded = isFolded(f);
                const same = look.changedSince(f) === false && sinceFilter;
                return (
                  <section
                    key={f.path}
                    ref={(el) => {
                      if (el) fileBlocks.current.set(f.path, el);
                      else fileBlocks.current.delete(f.path);
                    }}
                    className={`rv-file-view${f === current ? " rv-file-view--current" : ""}`}
                    aria-label={f.path}
                    onFocus={() => f !== current && select(f.path, false)}
                  >
                    <div className={`rv-filehead${folded ? " rv-filehead--folded" : ""}`}>
                      <button
                        type="button"
                        className="rv-icon-btn rv-fold"
                        aria-expanded={!folded}
                        aria-label={folded ? t("reviewer.unfold", { path: f.path }) : t("reviewer.fold", { path: f.path })}
                        onClick={() => setFolded(f, !folded)}
                      >
                        <DisclosureIcon open={!folded} />
                      </button>
                      <StatusLetter status={f.status} />
                      <PathLabel path={f.path} />
                      <span className="rv-filehead__stats">
                        <span className="plus">+{f.additions}</span> <span className="minus">−{f.deletions}</span>
                      </span>
                      {same && <span className="rv-filehead__same">{t("reviewer.since.same")}</span>}
                      <span className="rv-filehead__tools">
                        <button
                          type="button"
                          className="rv-icon-btn"
                          aria-label={t("reviewer.file.open")}
                          title={t("reviewer.file.open")}
                          onClick={() => fileMenu(f)[0]?.onSelect()}
                        >
                          <FileIcon />
                        </button>
                        <button
                          type="button"
                          className="rv-icon-btn"
                          aria-label={t("edit.here")}
                          title={t("edit.here")}
                          disabled={f.status === "deleted"}
                          onClick={() => nav.open({ copy, path: f.path, line: firstLine(f), view: "file", edit: true })}
                        >
                          <PencilIcon />
                        </button>
                        <ConfirmButton
                          small
                          quiet
                          className="rv-revert"
                          disabled={running || revert.isPending}
                          title={running ? t("workspace.changes.waitForAgent") : t("reviewer.revertFileHint")}
                          confirmLabel={t("reviewer.revertFileConfirm")}
                          onConfirm={() => revert.mutate({ path: f.path, hunk: null })}
                        >
                          <svg className="rv-revert__icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
                            <path d="M3.5 6.5h6a3 3 0 0 1 0 6H6" />
                            <path d="M6 3.5 3 6.5l3 3" />
                          </svg>
                          <span className="rv-revert__label">{t("reviewer.revertFile")}</span>
                        </ConfirmButton>
                      </span>
                    </div>
                    {folded ? (
                      <button type="button" className="rv-folded" onClick={() => setFolded(f, false)}>
                        {t("reviewer.showDiff", { n: f.additions + f.deletions })}
                      </button>
                    ) : (
                      <DiffView
                        copy={copy}
                        file={f}
                        layout={layout}
                        focusLine={review.selectedFile === f.path ? review.selectedLine : null}
                        focusSeq={review.selectedFile === f.path ? review.selectSeq : 0}
                        annotated={rules.linesOf(f.path)}
                        annotate={(line) => (
                          <LineWarnings warnings={rules.linesOf(f.path).get(line) ?? []} copy={copy} rules={rules} />
                        )}
                        hunkAction={
                          // A new, deleted or renamed file is taken back whole, from its header.
                          f.status === "modified" && !f.binary
                            ? (hunk) => (
                                <ConfirmButton
                                  small
                                  quiet
                                  className="rv-undo"
                                  disabled={running || revert.isPending}
                                  title={running ? t("workspace.changes.waitForAgent") : t("reviewer.undoHunkHint")}
                                  confirmLabel={t("reviewer.undoHunkConfirm")}
                                  onConfirm={() => revert.mutate({ path: f.path, hunk: hunk.header })}
                                >
                                  {t("reviewer.undoHunk")}
                                </ConfirmButton>
                              )
                            : undefined
                        }
                      />
                    )}
                  </section>
                );
              })}
            </div>
          </>
        )}

        {/* Always in reach, however long the diff: the decision on these changes. */}
        <div className="changes__footer rv-bar">
          {pending.length > 0 && preview && (
            <pre className="rv-bar__preview" aria-label={t("reviewer.bar.previewLabel")} tabIndex={0}>
              {review.message()}
            </pre>
          )}
          {pending.length > 0 && (
            <div className="rv-bar__status">
              <button
                type="button"
                className="rv-bar__count"
                aria-expanded={preview}
                title={t("reviewer.bar.preview")}
                onClick={() => setPreview((p) => !p)}
              >
                <CommentIcon />
                {pending.length === 1 ? t("reviewer.bar.pendingOne") : t("reviewer.bar.pending", { n: pending.length })}
                <DisclosureIcon open={preview} />
              </button>
              {running && <span className="muted small">{t("reviewer.bar.queuedShort")}</span>}
            </div>
          )}
          <div className="rv-bar__row">
            {pending.length > 0 ? (
              <>
                <Button
                  small
                  variant="primary"
                  disabled={review.sending || !review.canSend}
                  title={running ? t("reviewer.bar.queued") : t("reviewer.bar.requestChanges")}
                  onClick={() => void sendComments()}
                >
                  {pending.length === 1 ? t("reviewer.bar.sendOne") : t("reviewer.bar.sendMany", { n: pending.length })}
                </Button>
                <Button
                  small
                  disabled={running}
                  title={running ? t("workspace.changes.waitForAgent") : undefined}
                  onClick={() => setReviewing(true)}
                >
                  {t("workspace.changes.acceptMore")}
                </Button>
              </>
            ) : (
              <>
                {sentCount > 0 && (
                  <span className="muted small">{sentCount === 1 ? t("reviewer.bar.sentOne") : t("reviewer.bar.sent", { n: sentCount })}</span>
                )}
                <Button
                  small
                  variant="primary"
                  disabled={all.length === 0 || running}
                  title={running ? t("workspace.changes.waitForAgent") : undefined}
                  onClick={() => setReviewing(true)}
                >
                  {t("workspace.changes.acceptMore")}
                </Button>
              </>
            )}
            <ConfirmButton
              small
              className="changes__discard"
              confirmLabel={t("workspace.changes.discardConfirm")}
              onConfirm={() => discard.mutate(task.id)}
            >
              {t("workspace.changes.discard")}
            </ConfirmButton>
          </div>
        </div>
        {menu && (
          <ContextMenu
            at={menu.at}
            label={t("reviewer.file.more", { path: menu.file.path })}
            items={fileMenu(menu.file)}
            onClose={() => setMenu(null)}
          />
        )}
        {history && <HistoryDialog copy={copy} path={history} onClose={() => setHistory(null)} />}
        {reviewing && (
          <AcceptSheet
            task={task}
            onClose={() => setReviewing(false)}
            onAccepted={(branch) => accepted.show(task.id, branch)}
          />
        )}
      </div>
    </div>
  );
}
