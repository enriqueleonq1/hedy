// Memoria: one place for what the AIs know. A bar that searches the notes and,
// with Enter, asks them; "Para" picks whose memory; tabs for the notes, the
// skills, what waits for approval and the map of everything.

import { useCallback, useId, useState, type FormEvent } from "react";
import { useQuery } from "@tanstack/react-query";

import { errorMessage, useApi } from "../../api/context";
import type { AskScope, GraphNode, Overview, SourceRef } from "../../api/types";
import type { MemoryTab, View } from "../../components/Layout";
import { projectColor } from "../../components/projects";
import { Button } from "../../components/ui/Button";
import { EmptyState } from "../../components/ui/EmptyState";
import { rovingKeyDown } from "../../components/ui/roving";
import { Select } from "../../components/ui/Select";
import { useT, type MessageKey } from "../../i18n";
import { useInbox, type InboxItem } from "../../tasks/inbox";
import { useTeams } from "../../team/hooks";
import { AskPanel, MEMORY_GRAPH_KEY, type AskRequest } from "../ask/AskPanel";
import { revealHidden } from "../ask/citations";
import { MemoryGraphView } from "../ask/MemoryGraphView";
import { useCreate } from "../create/CreateProvider";
import { SkillsScreen } from "../skills/SkillsScreen";
import { ProjectHead, projectTabView, type ProjectTab } from "../workspace/ProjectHome";
import { NewNoteDialog } from "./NewNoteDialog";
import { NoteCard } from "./NoteCard";
import { NotesPanel } from "./NotesPanel";
import { SkillCard } from "./SkillCard";
import { memoryKey } from "./notes";
import { skillsKey } from "./skills";
import { NewSkillDialog, SkillsPanel } from "./SkillsPanel";
import "./memory.css";

const TABS: { id: MemoryTab; label: MessageKey }[] = [
  { id: "notes", label: "skills.tabNotes" },
  { id: "skills", label: "skills.tabSkills" },
  { id: "pending", label: "memory.tab.pending" },
  { id: "map", label: "memory.tab.map" },
];

/** "Para": everything, one project, or one team (asking only). */
type For = { kind: "all" } | { kind: "project"; path: string } | { kind: "team"; id: string };

const forValue = (f: For) => (f.kind === "all" ? "all" : f.kind === "project" ? `project:${f.path}` : `team:${f.id}`);
const forOf = (value: string): For =>
  value.startsWith("project:")
    ? { kind: "project", path: value.slice(8) }
    : value.startsWith("team:")
      ? { kind: "team", id: value.slice(5) }
      : { kind: "all" };
const askScope = (f: For): AskScope =>
  f.kind === "project" ? { kind: "project", project: f.path } : f.kind === "team" ? { kind: "team", team: f.id } : { kind: "mine" };

type Proposed = Extract<InboxItem, { kind: "note" | "skill" }>;

export function MemoryHub({
  overview,
  project,
  tab = "notes",
  onNavigate,
}: {
  overview: Overview;
  /** "Para" this project; unset, everything. */
  project?: string;
  tab?: MemoryTab;
  onNavigate: (view: View) => void;
}) {
  const t = useT();
  const api = useApi();
  const teams = (useTeams().data ?? []).filter((team) => !team.waiting);
  const inbox = useInbox();
  // A team is chosen for asking only, while the route stays where it was: any
  // navigation (a project picked, the sidebar, the palette) drops it.
  const [teamPick, setTeamPick] = useState<{ team: string; at: string | undefined; tab: MemoryTab } | null>(null);
  const team = teamPick && teamPick.at === project && teamPick.tab === tab ? teamPick.team : null;
  const setTeam = (id: string | null) => setTeamPick(id ? { team: id, at: project, tab } : null);
  const shown: For = team ? { kind: "team", id: team } : project ? { kind: "project", path: project } : { kind: "all" };
  const [asking, setAsking] = useState(false);
  const [query, setQuery] = useState("");
  const [request, setRequest] = useState<AskRequest | null>(null);
  const [cited, setCited] = useState<{ cited: { ref: SourceRef; n: number }[]; asked: number }>({ cited: [], asked: 0 });
  const [writing, setWriting] = useState<{ project: string; text: string } | null>(null);
  const [addingSkill, setAddingSkill] = useState(false);
  const [node, setNode] = useState<GraphNode | null>(null);
  const projectPath = shown.kind === "project" ? shown.path : null;
  // A project's map holds only what its tasks read (never another project, rule 4).
  const graph = useQuery({
    queryKey: [...MEMORY_GRAPH_KEY, projectPath],
    queryFn: () => api.memoryGraph(projectPath),
    enabled: tab === "map",
  });

  // A project's own lists (a global proposal shows in every project that sees it); else the inbox's, once each.
  const memory = useQuery({
    queryKey: memoryKey(projectPath ?? ""),
    queryFn: () => api.memory(projectPath ?? ""),
    enabled: !!projectPath,
  });
  const projectSkills = useQuery({
    queryKey: skillsKey(projectPath ?? ""),
    queryFn: () => api.skills(projectPath ?? ""),
    enabled: !!projectPath,
  });
  const proposals: Proposed[] = projectPath
    ? [
        ...(memory.data?.proposed ?? []).map((proposal) => ({ kind: "note" as const, key: `note:${proposal.note.id}`, project: projectPath, proposal })),
        ...(projectSkills.data?.proposed ?? []).map((proposal) => ({ kind: "skill" as const, key: `skill:${proposal.skill.id}`, project: projectPath, proposal })),
      ]
    : inbox.items.filter((entry): entry is Proposed => entry.kind === "note" || entry.kind === "skill");
  const info = overview.projects.find((p) => p.path === projectPath);

  const go = (next: { project?: string; tab?: MemoryTab }) => {
    const target = "project" in next ? next.project : project;
    // Another project's notes start unfiltered; an answer on screen stays.
    if (target !== project) setQuery("");
    onNavigate({ screen: "memory", project: target, tab: next.tab ?? tab });
  };
  const choose = (value: string) => {
    const next = forOf(value);
    setTeam(next.kind === "team" ? next.id : null);
    if (next.kind !== "team") go({ project: next.kind === "project" ? next.path : undefined });
  };
  const ask = (e: FormEvent) => {
    e.preventDefault();
    const text = query.trim();
    // One question at a time: each one is a model call.
    if (text && !asking) setRequest((r) => ({ text, scope: askScope(shown), seq: (r?.seq ?? 0) + 1 }));
  };
  const onCited = useCallback((list: { ref: SourceRef; n: number }[], asked: number) => setCited({ cited: list, asked }), []);
  // Typing searches the project's notes as it goes; Enter asks.
  const searching = tab === "notes" && !!projectPath ? query : null;
  const noProjects = overview.projects.length === 0;

  // "Para": everything, a project or a team.
  const forId = useId();
  const pickFor = (
    <span className="memory-hub__for">
      <label htmlFor={forId}>{t("memory.hub.for")}</label>
      <Select
        id={forId}
        variant="pill"
        value={forValue(shown)}
        onChange={choose}
        options={[
          { value: "all", label: t("memory.hub.forAll") },
          ...overview.projects.map((p) => ({ value: `project:${p.path}`, label: p.name })),
          ...teams.map((tm) => ({ value: `team:${tm.id}`, label: t("ask.scope.team", { name: tm.name }) })),
        ]}
      />
    </span>
  );
  // A project's memory is one of its tabs: the others are their own screens.
  const onTab = (next: ProjectTab) => {
    if (!projectPath) return;
    if (next !== "memory") onNavigate(projectTabView(next, projectPath));
  };

  return (
    <div className="screen memory-hub">
      {projectPath ? (
        // The same head as the project's other tabs; "Para" moves to the ask bar.
        <ProjectHead name={info?.name ?? projectPath} path={projectPath} current="memory" onTab={onTab} />
      ) : (
        <header className="page-head">
          <div>
            <h1>{t("memory.hub.title")}</h1>
            <p className="muted">{t("memory.hub.subtitle")}</p>
          </div>
          {pickFor}
        </header>
      )}

      {/* Without projects there is nothing to ask (a team's memory aside) and nothing to list yet. */}
      {(!noProjects || teams.length > 0) && (
        <>
          <form className="memory-hub__bar" role="search" onSubmit={ask}>
            {projectPath && pickFor}
            <input
              type="search"
              aria-label={t("memory.hub.ask")}
              placeholder={t(searching !== null ? "memory.hub.searchPlaceholder" : "memory.hub.askPlaceholder")}
              maxLength={1000}
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
            <Button variant="primary" type="submit" disabled={!query.trim() || asking}>
              {t("ask.submit")}
            </Button>
          </form>

          {request && (
            <AskPanel
              overview={overview}
              request={request}
              onCited={onCited}
              onOpenProject={(path) => {
                setTeam(null);
                go({ project: path, tab: "notes" });
              }}
              onWrite={(path, text) => setWriting({ project: path, text })}
              onBusy={setAsking}
              onClose={() => {
                setRequest(null);
                setAsking(false);
                setCited({ cited: [], asked: 0 });
              }}
            />
          )}
        </>
      )}

      {noProjects ? (
        <PickProject overview={overview} hint="memory.hub.pickNotes" onPick={(path) => go({ project: path })} />
      ) : (
        <>
          <div className="memory__tabs" role="tablist" aria-label={t("memory.hub.tabs")} onKeyDown={rovingKeyDown}>
            {TABS.map(({ id, label }) => (
              <button
                key={id}
                type="button"
                role="tab"
                id={`memory-tab-${id}`}
                aria-selected={tab === id}
                // Only the shown panel exists: the others' tabs point nowhere.
                aria-controls={tab === id ? `memory-panel-${id}` : undefined}
                tabIndex={tab === id ? 0 : -1}
                className="side-tab"
                onClick={() => go({ tab: id })}
              >
                {t(label)}
                {id === "pending" && proposals.length > 0 && <span className="memory__badge">{proposals.length}</span>}
              </button>
            ))}
          </div>

          <div role="tabpanel" id={`memory-panel-${tab}`} aria-labelledby={`memory-tab-${tab}`} className="memory__panel-body">
            {tab === "notes" &&
              (projectPath ? (
                <NotesPanel key={projectPath} overview={overview} project={projectPath} query={searching ?? ""} />
              ) : (
                <PickProject overview={overview} hint={shown.kind === "team" ? "memory.hub.teamNotes" : "memory.hub.pickNotes"} onPick={(path) => go({ project: path })} />
              ))}
            {tab === "skills" &&
              (projectPath ? (
                <>
                  <div className="memory__panel-tools">
                    <Button variant="primary" onClick={() => setAddingSkill(true)}>
                      {t("skills.newButton")}
                    </Button>
                    <Button variant="ghost" onClick={() => go({ project: undefined })}>
                      {t("memory.hub.allSkills")}
                    </Button>
                  </div>
                  <SkillsPanel project={projectPath} skills={projectSkills} onAdd={() => setAddingSkill(true)} />
                </>
              ) : (
                <SkillsScreen overview={overview} embedded />
              ))}
            {tab === "pending" &&
              (proposals.length === 0 ? (
                <EmptyState
                  title={t("memory.hub.nothingPending")}
                  text={t("memory.hub.nothingPendingHint")}
                  actions={<Button onClick={() => go({ tab: "notes" })}>{t("memory.hub.seeNotes")}</Button>}
                />
              ) : (
                <ul className="memory__list">
                  {proposals.map((entry) =>
                    entry.kind === "note" ? (
                      <NoteCard
                        key={entry.key}
                        project={entry.project}
                        note={entry.proposal.note}
                        replaces={entry.proposal.replaces}
                        similar={entry.proposal.similar}
                      />
                    ) : (
                      <SkillCard
                        key={entry.key}
                        project={entry.project}
                        skill={entry.proposal.skill}
                        replaces={entry.proposal.replaces}
                        canBeGlobal={!overview.projects.find((p) => p.path === entry.project)?.protected}
                      />
                    ),
                  )}
                </ul>
              ))}
            {tab === "map" &&
              (graph.data && graph.data.nodes.some((n) => n.kind === "note") ? (
                <div className="memory-hub__map">
                  <MemoryGraphView graph={graph.data} cited={cited.cited} answer={cited.asked} onSelect={setNode} />
                  {node && (
                    <aside className="ask-node" aria-label={t(`ask.node.${node.kind}`)}>
                      <div className="ask-node__head">
                        <span className="ask__label">{t(`ask.node.${node.kind}`)}</span>
                        <button type="button" className="ask-node__close" onClick={() => setNode(null)}>
                          {t("ask.node.close")}
                        </button>
                      </div>
                      <p className="ask-node__text">{revealHidden(node.label)}</p>
                    </aside>
                  )}
                </div>
              ) : (
                <div className="ask-graph ask-graph--empty">
                  {graph.isError ? (
                    <EmptyState
                      error
                      title={t("memory.hub.mapError")}
                      text={errorMessage(graph.error, t)}
                      onRetry={() => void graph.refetch()}
                    />
                  ) : (
                    <p>{graph.isLoading ? t("ask.thinking") : t("ask.graph.empty")}</p>
                  )}
                </div>
              ))}
          </div>
        </>
      )}

      <details className="memory-hub__how">
        <summary>{t("memory.hub.how")}</summary>
        <p className="small muted">{t("memory.hub.howText")}</p>
        {/* Where the AIs read the skills: detail for whoever wants it, out of the list's way. */}
        {tab === "skills" && (
          <>
            <p className="small muted">{t("skills.where.native")}</p>
            <p className="small muted">{t("skills.where.tools")}</p>
            <p className="small muted">{t("skills.where.own")}</p>
          </>
        )}
      </details>

      {writing && (
        <NewNoteDialog
          project={writing.project}
          // A protected project keeps its notes to itself (rule 4).
          canBeGlobal={!overview.projects.find((p) => p.path === writing.project)?.protected}
          initialText={writing.text}
          onClose={() => setWriting(null)}
        />
      )}
      {addingSkill && projectPath && (
        <NewSkillDialog project={projectPath} canBeGlobal={!info?.protected} onClose={() => setAddingSkill(false)} />
      )}
    </div>
  );
}

/** Notes live in a project: with "Para" on everything, which one (or, with none yet, how to start one). */
function PickProject({ overview, hint, onPick }: { overview: Overview; hint: MessageKey; onPick: (path: string) => void }) {
  const t = useT();
  const create = useCreate();
  if (overview.projects.length === 0) {
    return (
      <EmptyState
        title={t("memory.hub.noProjects")}
        text={t("memory.hub.noProjectsText")}
        actions={
          <>
            <Button variant="primary" onClick={() => create.newProject()}>
              {t("create.newProject")}
            </Button>
            <Button onClick={create.openFolder}>{t("create.openFolder")}</Button>
          </>
        }
      />
    );
  }
  return (
    <div className="memory-hub__pick">
      <p className="muted">{t(hint)}</p>
      <ul className="project-tasks__list">
        {overview.projects.map((p) => (
          <li key={p.path}>
            <button type="button" className="project-task memory-hub__project" onClick={() => onPick(p.path)}>
              <span className="dot" style={{ background: projectColor(p, overview.accounts) }} aria-hidden />
              <span className="project-task__title">{p.name}</span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
