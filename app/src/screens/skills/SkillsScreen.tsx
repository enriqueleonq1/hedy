import { useMemo, useState } from "react";

import { errorMessage } from "../../api/context";
import type { Overview, Project, SkillOverview, SkillVerdict } from "../../api/types";
import { Button } from "../../components/ui/Button";
import { EmptyState } from "../../components/ui/EmptyState";
import { formatTokens } from "../../format";
import { useT } from "../../i18n";
import { ExportDialog, ImportDialog } from "./SkillDialogs";
import { SkillDetail } from "./SkillDetail";
import { TrialDialog } from "./TrialDialog";
import { useBackgroundTrials } from "./backgroundTrials";
import { useSkillsOverview, verdictKey } from "./library";


type Filter = "all" | "global" | "project" | "proposed";

/** The verdict a skill shows: its trial's, else a warning the analysis suggests, else untested. */
export function shownVerdict(item: SkillOverview): SkillVerdict {
  if (item.trial) return item.trial.verdict;
  return item.verdict === "useful" ? "untested" : item.verdict;
}

/** Where a skill is edited, reviewed and tried from: its project, or one that sees global skills. */
export function homeProject(item: SkillOverview, projects: Project[]): string | null {
  return item.skill.project ?? projects.find((p) => !p.protected)?.path ?? null;
}

/**
 * Every skill in one place: the global ones and each project's, with a search,
 * filters and the selected one in detail (what it costs, what Hedy measures,
 * its trial, "Usar también fuera de Hedy" and its steps).
 */
export function SkillsScreen({
  overview,
  embedded = false,
}: {
  overview: Overview;
  /** Inside Memoria's Habilidades tab: its title is the tab's. */
  embedded?: boolean;
}) {
  const t = useT();
  const skills = useSkillsOverview();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [selected, setSelected] = useState<number | null>(null);
  const [dialog, setDialog] = useState<"import" | "export" | null>(null);
  const [trying, setTrying] = useState<SkillOverview | null>(null);
  const background = useBackgroundTrials();

  const all = useMemo(() => skills.data ?? [], [skills.data]);
  const counts = {
    all: all.length,
    global: all.filter((s) => s.skill.project === null).length,
    project: all.filter((s) => s.skill.project !== null).length,
    proposed: all.filter((s) => s.skill.status === "proposed").length,
  };
  const needle = query.trim().toLowerCase();
  const shown = all.filter((s) => {
    const inFilter =
      filter === "all" ||
      (filter === "global" && s.skill.project === null) ||
      (filter === "project" && s.skill.project !== null) ||
      (filter === "proposed" && s.skill.status === "proposed");
    const matches =
      needle === "" ||
      s.skill.name.toLowerCase().includes(needle) ||
      s.skill.description.toLowerCase().includes(needle) ||
      (s.projectName ?? "").toLowerCase().includes(needle);
    return inFilter && matches;
  });
  const current = shown.find((s) => s.skill.id === selected) ?? shown[0] ?? null;
  // Why Importar or Exportar can't be used yet, said under them.
  const noProjects = overview.projects.length === 0;
  const noSkills = skills.isSuccess && all.length === 0;
  const blocked = [noProjects && t("skillLib.importNeedsProject"), noSkills && t("skillLib.exportNeedsSkills")].filter(Boolean).join(" ");

  return (
    <div className={embedded ? "skill-lib skill-lib--embedded" : "screen skill-lib"}>
      <header className="skill-lib__head">
        <div className="skill-lib__titles">
          {!embedded && <h1>{t("skillLib.title")}</h1>}
          <p className="muted">{t("skillLib.subtitle")}</p>
        </div>
        <div className="skill-lib__actions">
          <Button
            disabled={noSkills}
            title={noSkills ? t("skillLib.exportNeedsSkills") : undefined}
            aria-describedby={noSkills ? "skill-lib-blocked" : undefined}
            onClick={() => setDialog("export")}
          >
            {t("skillLib.export")}
          </Button>
          <Button
            variant="primary"
            disabled={noProjects}
            title={noProjects ? t("skillLib.importNeedsProject") : undefined}
            aria-describedby={noProjects ? "skill-lib-blocked" : undefined}
            onClick={() => setDialog("import")}
          >
            {t("skillLib.import")}
          </Button>
          {blocked && (
            <p id="skill-lib-blocked" className="small muted skill-lib__blocked">
              {blocked}
            </p>
          )}
        </div>
      </header>

      <div className="skill-lib__toolbar">
        <input
          type="search"
          className="skill-lib__search"
          aria-label={t("skillLib.search")}
          placeholder={t("skillLib.search")}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <div className="skill-lib__filters" role="group" aria-label={t("skillLib.filters")}>
          {(["all", "global", "project", "proposed"] as const).map((f) => (
            <button
              key={f}
              type="button"
              aria-pressed={filter === f}
              className="skill-lib__filter"
              onClick={() => setFilter(f)}
            >
              {t(`skillLib.filter.${f}`, { n: counts[f] })}
            </button>
          ))}
        </div>
      </div>

      {skills.isPending ? (
        <p className="muted skill-lib__state">{t("skillLib.loading")}</p>
      ) : skills.isError ? (
        <EmptyState
          error
          title={t("skillLib.loadError")}
          text={errorMessage(skills.error, t)}
          onRetry={() => void skills.refetch()}
        />
      ) : all.length === 0 ? (
        <EmptyState
          title={t("skillLib.empty")}
          text={t("skillLib.emptyHint")}
          actions={
            noProjects ? undefined : (
              <Button variant="primary" onClick={() => setDialog("import")}>
                {t("skillLib.import")}
              </Button>
            )
          }
        />
      ) : (
        <div className="skill-lib__body">
          <ul className="skill-lib__list" aria-label={t("skillLib.list")}>
            {shown.length === 0 && <li className="muted skill-lib__none">{t("skillLib.noMatch")}</li>}
            {shown.map((item) => (
              <li key={item.skill.id}>
                <SkillRow item={item} selected={item.skill.id === current?.skill.id} onSelect={() => setSelected(item.skill.id)} />
              </li>
            ))}
          </ul>
          {current ? (
            <SkillDetail
              key={current.skill.id}
              item={current}
              projects={overview.projects}
              onTry={() => setTrying(current)}
            />
          ) : (
            <p className="muted skill-lib__pick">{t("skillLib.pick")}</p>
          )}
        </div>
      )}

      {dialog === "import" && <ImportDialog projects={overview.projects} onClose={() => setDialog(null)} />}
      {dialog === "export" && <ExportDialog skills={all} onClose={() => setDialog(null)} />}
      {trying && (
        <TrialDialog
          item={trying}
          projects={overview.projects}
          onClose={() => setTrying(null)}
          onBackground={(trial) => {
            background.add({ trial, name: trying.skill.name });
            setTrying(null);
          }}
        />
      )}
    </div>
  );
}

function SkillRow({ item, selected, onSelect }: { item: SkillOverview; selected: boolean; onSelect: () => void }) {
  const t = useT();
  const verdict = shownVerdict(item);
  const proposed = item.skill.status === "proposed";
  const meta = [
    item.projectName ?? t("skillLib.meta.global"),
    item.skill.author === "user" ? t("skillLib.meta.you") : item.skill.author,
    item.outside ? t("skillLib.meta.outside") : t("skillLib.meta.tokens", { n: formatTokens(item.tokens) }),
  ];
  // A tag only when it says something: a proposal (or a change to an approved
  // skill of the same name), or what a trial or the analysis found. "Sin
  // probar" on every row said nothing.
  const tag = proposed
    ? { className: "verdict verdict--proposed", text: t(item.replaces ? "skillLib.meta.change" : "skillLib.meta.proposalTag") }
    : verdict !== "untested"
      ? { className: `verdict verdict--${verdict}`, text: t(verdictKey[verdict]) }
      : null;
  return (
    <button
      type="button"
      className={`skill-row${proposed ? " skill-row--proposed" : ""}`}
      aria-current={selected ? "true" : undefined}
      onClick={onSelect}
    >
      <span className="skill-row__top">
        <span className="skill-row__name">{item.skill.name}</span>
        {tag && <span className={tag.className}>{tag.text}</span>}
      </span>
      <span className="skill-row__description">{item.skill.description}</span>
      <span className="skill-row__meta">{meta.join(" · ")}</span>
    </button>
  );
}

/**
 * Trials the user left running ("Seguir en segundo plano"): looked at while
 * the section is open, so their result reaches the list and is said once.
 */
