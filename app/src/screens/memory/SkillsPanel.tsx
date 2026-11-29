import type { UseQueryResult } from "@tanstack/react-query";
import { useId, useState } from "react";

import { errorMessage } from "../../api/context";
import type { SkillsView } from "../../api/types";
import { Button } from "../../components/ui/Button";
import { Dialog } from "../../components/ui/Dialog";
import { EmptyState } from "../../components/ui/EmptyState";
import { useT } from "../../i18n";
import { SkillCard } from "./SkillCard";
import { SkillForm } from "./SkillForm";
import { useFilesNotice, useSkillAction } from "./skills";

/**
 * The "Habilidades" tab of the memory screen: proposals first, then approved
 * skills. Where the AIs read them is in Memoria's «Cómo funciona».
 */
export function SkillsPanel({
  project,
  skills,
  onAdd,
}: {
  project: string;
  skills: UseQueryResult<SkillsView>;
  onAdd: () => void;
}) {
  const t = useT();
  if (skills.isPending) return <p className="muted">{t("skills.loading")}</p>;
  if (skills.isError) {
    return (
      <EmptyState
        error
        title={t("skills.loadError")}
        text={errorMessage(skills.error, t)}
        onRetry={() => void skills.refetch()}
      />
    );
  }
  const view = skills.data;
  const own = view.approved.filter((s) => s.project !== null);
  const global = view.approved.filter((s) => s.project === null);
  const canBeGlobal = !view.protected;
  const empty = view.approved.length === 0 && view.proposed.length === 0;
  return (
    <>
      {view.protected && <p className="hint">{t("skills.protected")}</p>}
      <div className="memory__layout memory__layout--single">
        <div className="memory__main">
          {view.proposed.length > 0 && (
            <section aria-labelledby="skills-proposed">
              <h2 id="skills-proposed" className="memory__group-title">
                {t("skills.group.proposed")}
              </h2>
              <ul className="memory__list">
                {view.proposed.map((p) => (
                  <SkillCard
                    key={p.skill.id}
                    project={project}
                    skill={p.skill}
                    replaces={p.replaces}
                    canBeGlobal={canBeGlobal}
                  />
                ))}
              </ul>
            </section>
          )}
          {own.length > 0 && (
            <section aria-labelledby="skills-project">
              <h2 id="skills-project" className="memory__group-title">
                {t("skills.group.project")}
              </h2>
              <ul className="memory__list">
                {own.map((s) => (
                  <SkillCard key={s.id} project={project} skill={s} canBeGlobal={canBeGlobal} />
                ))}
              </ul>
            </section>
          )}
          {global.length > 0 && (
            <section aria-labelledby="skills-global">
              <h2 id="skills-global" className="memory__group-title">
                {t("skills.group.global")}
              </h2>
              <ul className="memory__list">
                {global.map((s) => (
                  <SkillCard key={s.id} project={project} skill={s} canBeGlobal={canBeGlobal} />
                ))}
              </ul>
            </section>
          )}
          {empty && (
            <EmptyState
              title={t("skills.empty")}
              text={t("skills.emptyHint")}
              actions={
                <Button variant="primary" onClick={onAdd}>
                  {t("skills.newButton")}
                </Button>
              }
            />
          )}
        </div>
      </div>
    </>
  );
}

/** A skill written by the user: approved right away. */
export function NewSkillDialog({
  project,
  canBeGlobal,
  onClose,
}: {
  project: string;
  canBeGlobal: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const notice = useFilesNotice();
  const add = useSkillAction(project, (api, draft: Parameters<typeof api.addSkill>[1]) => api.addSkill(project, draft));
  const formId = useId();
  const [ready, setReady] = useState(false);
  return (
    <Dialog
      title={t("skills.new.title")}
      onClose={onClose}
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" form={formId} variant="primary" disabled={!ready || add.isPending}>
            {t("skills.new.save")}
          </Button>
        </>
      }
    >
      <SkillForm
        formId={formId}
        onReady={setReady}
        initial={{ name: "", description: "", body: "", global: false }}
        canBeGlobal={canBeGlobal}
        busy={add.isPending}
        submitLabel={t("skills.new.save")}
        onCancel={onClose}
        onSubmit={(draft) =>
          add.mutate(draft, {
            onSuccess: (change) => {
              notice("saved", change.skill.name, change.files, t);
              onClose();
            },
          })
        }
      />
    </Dialog>
  );
}
