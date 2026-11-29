import { useEffect, useId, useRef, useState } from "react";

import { LOGIN_HINT } from "../../components/providers";
import { OVERVIEW_KEY, useAction } from "../../api/context";
import { useVpnStatus, VPN_KEY } from "../../api/vpn";
import type { Account, Overview } from "../../api/types";
import { accountSubtitle, LoginStatus } from "../../components/accounts";
import { Mascot } from "../../components/Mascot/Mascot";
import { useTerminals } from "../../components/Terminal/TerminalProvider";
import { Button } from "../../components/ui/Button";
import { Dialog } from "../../components/ui/Dialog";
import { Disclosure } from "../../components/ui/Disclosure";
import { EmptyState } from "../../components/ui/EmptyState";
import { PencilIcon, ShieldCheckIcon, ShieldOffIcon } from "../../components/ui/icons";
import { Switch } from "../../components/ui/controls";
import { MenuButton, type MenuItem } from "../../components/ui/Menu";
import { useT } from "../../i18n";
import { DEFAULT_ACCOUNT_COLOR } from "../../theme/tokens";
import { useActivity } from "../../tasks/hooks";
import { AccountPlan, HedyWeek, PausedLine, pausedOn, type Paused } from "./AccountPlan";
import { AddAccountDialog } from "./AddAccountDialog";
import { ApiAdvanced } from "./ApiAdvanced";
import { ApiKeyDialog } from "./ApiKeyDialog";
import { ProjectsTable } from "./ProjectsTable";
import { SpendByClient } from "./SpendByClient";
import "../../styles/accounts.css";

/**
 * Ajustes → Cuentas: a calm list of the accounts, one meter per plan window,
 * then the projects table. `focus`: the account scrolled to, highlighted and
 * focused (from the sidebar or the palette).
 */
export function AccountsScreen({ overview, focus }: { overview: Overview; focus?: string }) {
  const t = useT();
  const activity = useActivity().data;
  const [adding, setAdding] = useState(false);
  const [keyFor, setKeyFor] = useState<Account | null>(null);
  const projectName = (path: string) => overview.projects.find((p) => p.path === path)?.name ?? path;
  const none = overview.accounts.length === 0;

  return (
    <div className="screen">
      <header className="page-head">
        <div>
          <h1>{t("accounts.title")}</h1>
          <p className="muted">{t("accounts.subtitle")}</p>
        </div>
        {/* With none yet, the empty state's button is the one way in. */}
        {!none && (
          <Button variant="primary" onClick={() => setAdding(true)}>
            {t("common.addAccountButton")}
          </Button>
        )}
      </header>

      {none ? (
        <div className="card">
          <EmptyState
            art={<Mascot color={DEFAULT_ACCOUNT_COLOR} state="idle" size={110} />}
            title={t("accounts.emptyTitle")}
            text={t("accounts.empty")}
            actions={
              <Button variant="primary" onClick={() => setAdding(true)}>
                {t("welcome.addFirstAccount")}
              </Button>
            }
          />
        </div>
      ) : (
        <div className="account-list">
          {overview.accounts.map((a) => (
            <AccountCard
              key={a.id}
              account={a}
              overview={overview}
              projects={a.projects.map((path) => ({ path, name: projectName(path) }))}
              paused={pausedOn(a, activity)}
              isDefault={overview.defaultAccount === a.id}
              focused={focus === a.id}
              onApiKey={() => setKeyFor(a)}
            />
          ))}
        </div>
      )}

      {/* Said once for every card: where the figures come from. */}
      {!none && <HowUsageWorks />}

      {/* Without accounts nor projects the table would only say why it is empty. */}
      {!(none && overview.projects.length === 0) && <ProjectsTable overview={overview} />}
      {/* Only once some project has a client: without one it would be a single "Sin cliente" row. */}
      {overview.projects.some((p) => p.client) && <SpendByClient />}

      {adding && (
        <AddAccountDialog overview={overview} onClose={() => setAdding(false)} onNeedsKey={(account) => setKeyFor(account)} />
      )}
      {keyFor && <ApiKeyDialog account={keyFor} onClose={() => setKeyFor(null)} />}
    </div>
  );
}

/** Where the plan's figures and Hedy's tokens come from, one click away. */
function HowUsageWorks() {
  const t = useT();
  const [open, setOpen] = useState(false);
  const id = useId();
  return (
    <div className="accounts__how">
      <Disclosure open={open} controls={id} onToggle={() => setOpen((o) => !o)}>
        {t("common.howItWorks")}
      </Disclosure>
      <p id={id} className="small muted" hidden={!open}>
        {t("accounts.note")}
      </p>
    </div>
  );
}

/**
 * The name, renamed in place: from the pencil (shown on hover or focus), a
 * double-click on the name or the card's menu. Enter or leaving saves, Escape
 * cancels; Enter and Escape give the focus back to the pencil.
 */
function AccountName({
  account,
  editing,
  setEditing,
}: {
  account: Account;
  editing: boolean;
  setEditing: (editing: boolean) => void;
}) {
  const t = useT();
  const rename = useAction((api, name: string) => api.renameAccount(account.id, name));
  const wrap = useRef<HTMLDivElement>(null);
  const refocus = useRef(false);
  useEffect(() => {
    if (editing || !refocus.current) return;
    refocus.current = false;
    wrap.current?.querySelector<HTMLButtonElement>(".account-card__rename")?.focus();
  }, [editing]);

  if (!editing) {
    return (
      <div ref={wrap} className="account-card__name">
        <h3 title={t("accounts.card.renameHint")} onDoubleClick={() => setEditing(true)}>
          {account.name}
        </h3>
        <Button
          small
          variant="ghost"
          className="account-card__rename"
          aria-label={t("accounts.card.rename", { name: account.name })}
          title={t("accounts.card.renameHint")}
          onClick={() => setEditing(true)}
        >
          <PencilIcon />
        </Button>
      </div>
    );
  }

  const save = (value: string) => {
    setEditing(false);
    const name = value.trim();
    if (name && name !== account.name) rename.mutate(name);
  };
  return (
    <input
      className="account-card__name-input"
      aria-label={t("accounts.card.nameLabel")}
      defaultValue={account.name}
      maxLength={60}
      autoFocus
      onFocus={(e) => e.target.select()}
      onBlur={(e) => save(e.target.value)}
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          refocus.current = true;
          e.currentTarget.blur();
        }
        if (e.key === "Escape") {
          refocus.current = true;
          setEditing(false);
        }
      }}
    />
  );
}

/** Asks before deleting: Hedy stops using the account, its login folder stays. */
function RemoveAccountDialog({
  account,
  onConfirm,
  onClose,
}: {
  account: Account;
  onConfirm: () => void;
  onClose: () => void;
}) {
  const t = useT();
  return (
    <Dialog
      title={t("accounts.card.removeTitle", { name: account.name })}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t("common.cancel")}</Button>
          <Button
            variant="danger"
            onClick={() => {
              onClose();
              onConfirm();
            }}
          >
            {t("accounts.card.remove")}
          </Button>
        </>
      }
    >
      <p>{t("accounts.card.removeHint")}.</p>
    </Dialog>
  );
}

function AccountCard({
  account,
  overview,
  projects,
  paused,
  isDefault,
  focused,
  onApiKey,
}: {
  account: Account;
  overview: Overview;
  projects: { path: string; name: string }[];
  paused: Paused | null;
  isDefault: boolean;
  focused: boolean;
  onApiKey: () => void;
}) {
  const card = useRef<HTMLElement>(null);
  useEffect(() => {
    if (!focused || !card.current) return;
    const reduced = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    card.current.scrollIntoView?.({ block: "center", behavior: reduced ? "auto" : "smooth" });
    card.current.focus({ preventScroll: true });
  }, [focused]);
  const t = useT();
  const terminals = useTerminals();
  const makeDefault = useAction((api) => api.setDefaultAccount(account.id));
  const remove = useAction((api) => api.removeAccount(account.id));
  const [editing, setEditing] = useState(false);
  const [removing, setRemoving] = useState(false);
  const loggedIn = account.login.state === "loggedIn";
  const subscription = account.kind === "subscription";
  const classes = ["account-card", focused && "account-card--focus"];
  const loginHint = LOGIN_HINT[account.provider];
  const login = () => terminals.open({ kind: "login", account: account.id }, `Login · ${account.name}`);
  // The default is offered everywhere, so a protected project's account cannot be it.
  const reservedBy = overview.projects.find((p) => p.protected && p.account === account.id);

  // The one action the account needs stays visible (signing in, saving the key);
  // the rest live in the menu, with deleting set apart at the end.
  const items: MenuItem[] = [
    { label: t("accounts.card.renameItem"), onSelect: () => setEditing(true) },
    ...(isDefault
      ? []
      : [
          {
            label: t("accounts.card.makeDefault"),
            onSelect: () => makeDefault.mutate(undefined),
            disabled: !!reservedBy,
            hint: reservedBy && t("accounts.card.makeDefaultReserved", { name: reservedBy.name }),
          },
        ]),
    ...(!loggedIn
      ? []
      : subscription
        ? [{ label: t("accounts.card.reconnect"), onSelect: login }]
        : [{ label: t("accounts.card.changeKey"), onSelect: onApiKey }]),
    { label: t("accounts.card.remove"), onSelect: () => setRemoving(true), danger: true, separatorBefore: true },
  ];

  return (
    <article ref={card} tabIndex={-1} className={classes.filter(Boolean).join(" ")} aria-label={account.name}>
      <header className="account-card__head">
        <span className="dot account-card__dot" style={{ background: account.color }} aria-hidden />
        <div className="account-card__title">
          <AccountName account={account} editing={editing} setEditing={setEditing} />
          <p className="account-card__sub">
            <span>{accountSubtitle(account, t)}</span>
            <LoginStatus account={account} />
            {isDefault && <span className="pill pill--current">{t("accounts.card.default")}</span>}
          </p>
        </div>
        <MenuButton label={t("accounts.card.actions", { name: account.name })} items={items} />
      </header>

      <div className="account-card__body">
        {paused && <PausedLine paused={paused} projects={overview.projects} />}
        <AccountPlan account={account} />
        <HedyWeek account={account} />

        {/* Said as what it is (not pills that look like filters); each opens its settings. */}
        {projects.length > 0 && (
          <p className="account-card__projects">
            <span className="muted">{t("accounts.card.projects")}</span>{" "}
            {projects.map((p, i) => (
              <span key={p.path}>
                {i > 0 && ", "}
                <a
                  className="account-card__project"
                  href={`#ps=${encodeURIComponent(p.path)}`}
                  title={t("projectSettings.title", { name: p.name })}
                >
                  {p.name}
                </a>
              </span>
            ))}
          </p>
        )}

        <AccountVpn account={account} />

        {/* One primary per view (Agregar cuenta): the card's own action is secondary. */}
        {!loggedIn && (
          <div className="account-card__action">
            {subscription && loginHint && <p className="small muted">{t(loginHint)}</p>}
            {subscription ? (
              <Button small onClick={login}>
                {t("accounts.card.signIn")}
              </Button>
            ) : (
              <Button small onClick={onApiKey}>
                {t("accounts.card.saveKey")}
              </Button>
            )}
          </div>
        )}

        {account.defaultFolder && <p className="usage__note">{t("accounts.card.defaultFolderNote")}</p>}
        <ApiAdvanced account={account} overview={overview} />
      </div>

      {removing && (
        <RemoveAccountDialog
          account={account}
          onConfirm={() => remove.mutate(undefined)}
          onClose={() => setRemoving(false)}
        />
      )}
    </article>
  );
}

/**
 * «Usar solo con VPN» (docs/decisions.md §63): Hedy never runs a VPN, it only
 * looks whether traffic leaves through one. When on, the VPN right now.
 */
function AccountVpn({ account }: { account: Account }) {
  const t = useT();
  const vpn = useVpnStatus();
  const toggle = useAction((api, on: boolean) => api.setAccountVpn(account.id, on), { invalidate: [OVERVIEW_KEY, VPN_KEY] });
  // The switch moves at once; the overview catches up when the call ends.
  const on = toggle.isPending ? !!toggle.variables : !!account.vpnRequired;
  const hint =
    account.kind === "apiKey"
      ? t("vpn.card.hintApi", { provider: account.providerName })
      : t("vpn.card.hint");
  const state = vpn.data;
  const iface = state?.interface ?? null;
  return (
    <div className="account-vpn">
      <div className="account-vpn__text">
        <span className="account-vpn__label">{t("vpn.card.label")}</span>
        <p className="account-vpn__hint">{hint}</p>
        {on && state && (
          <p className={`account-vpn__state account-vpn__state--${state.active ? "on" : "off"}`}>
            {state.active ? <ShieldCheckIcon /> : <ShieldOffIcon />}
            {state.active
              ? iface
                ? t("vpn.card.active", { iface })
                : t("vpn.card.activeBare")
              : iface
                ? t("vpn.card.inactive", { iface })
                : t("vpn.card.inactiveBare")}
          </p>
        )}
      </div>
      <Switch
        checked={on}
        disabled={toggle.isPending}
        label={t("vpn.card.switch", { name: account.name })}
        onChange={(next) => toggle.mutate(next)}
      />
    </div>
  );
}
