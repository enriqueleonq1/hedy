import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient } from "@tanstack/react-query";

import { App } from "../../App";
import { MockApi } from "../../api/MockApi";
import { fileVersion } from "./reviewed";

vi.mock("../../components/Terminal/TerminalView", () => ({ TerminalView: () => null }));

const SLOW = { timeout: 8000 };
const TASK = "Arregla el cálculo de impuestos en las facturas";

function setup(language: "es" | "en" = "es") {
  const api = MockApi.withSampleData().withSampleActivity();
  api.delayMs = 0;
  if (language === "en") void api.setSetting("ui.language", "en");
  render(<App api={api} queryClient={new QueryClient({ defaultOptions: { queries: { retry: false } } })} />);
  return { api, user: userEvent.setup() };
}

/** Opens the sample task with changes to review (hedy, "s5") from the board. */
async function openReviewTask(user: ReturnType<typeof userEvent.setup>, board: RegExp) {
  await user.click(await screen.findByRole("button", { name: board }, SLOW));
  await user.click(await screen.findByRole("button", { name: new RegExp(TASK) }, SLOW));
  return screen.findByRole("list", { name: /Archivos cambiados|Changed files/ }, SLOW);
}

describe("Review before accepting", () => {
  afterEach(() => {
    history.replaceState(null, "", "#");
    localStorage.clear();
  });

  it("shows what will be merged, warns about failed tests and uses the edited message", async () => {
    const { api, user } = setup();
    await openReviewTask(user, /^Inicio/);
    await user.click(screen.getByRole("button", { name: "Aceptar cambios…" }));

    const sheet = await screen.findByRole("dialog", { name: "Aceptar cambios" });
    expect(
      await within(sheet).findByText("Se integra en main desde hedy/arregla-el-calculo-de-impuestos-s5."),
    ).toBeInTheDocument();
    expect(within(sheet).getByText("Archivos: 3")).toBeInTheDocument();
    expect(within(sheet).getByText("9 líneas añadidas y 3 eliminadas")).toBeInTheDocument();
    expect(
      within(sheet).getByText(/Los últimos tests fallaron: pytest tests\/test_facturas\.py\. Puedes aceptar igual\./),
    ).toBeInTheDocument();
    const message = within(sheet).getByLabelText("Mensaje del commit");
    expect(message).toHaveValue(`${TASK}\n\nEl IVA se redondea por línea y no al total.`);

    await user.clear(message);
    await user.type(message, "fix: IVA por línea");
    await user.click(within(sheet).getByRole("button", { name: "Aceptar y unir" }));

    expect(await screen.findByText("Cambios integrados en main.")).toBeInTheDocument();
    expect(api.commitMessages.get("s5")).toBe("fix: IVA por línea");
    expect(api.acceptModes.get("s5")).toBe("merge");
    // The folder has a remote: publishing is offered next, and can wait.
    const publish = await screen.findByRole("dialog", { name: "Publicar" });
    await user.click(within(publish).getByRole("button", { name: "Ahora no" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(await screen.findByText(/ya se aceptó/)).toBeInTheDocument();
  });

  it("cancels without merging", async () => {
    const { api, user } = setup();
    await openReviewTask(user, /^Inicio/);
    await user.click(screen.getByRole("button", { name: "Aceptar cambios…" }));
    const sheet = await screen.findByRole("dialog", { name: "Aceptar cambios" });
    await user.click(within(sheet).getByRole("button", { name: "Cancelar" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(api.commitMessages.has("s5")).toBe(false);
    expect(screen.getByRole("list", { name: "Archivos cambiados" })).toBeInTheDocument();
  });

  it("says when the summary did not load, and tries again", async () => {
    const { api, user } = setup();
    const preview = api.acceptPreview.bind(api);
    vi.spyOn(api, "acceptPreview").mockRejectedValueOnce("git está ocupado").mockImplementation(preview);
    await openReviewTask(user, /^Inicio/);
    await user.click(screen.getByRole("button", { name: "Aceptar cambios…" }));
    const sheet = await screen.findByRole("dialog", { name: "Aceptar cambios" });
    expect(await within(sheet).findByText("No se pudo preparar el resumen.")).toBeInTheDocument();
    const alert = within(sheet).getByRole("alert");
    expect(alert).toHaveTextContent("git está ocupado");
    await user.click(within(alert).getByRole("button", { name: "Reintentar" }));
    expect(await within(sheet).findByText("Archivos: 3")).toBeInTheDocument();
    expect(within(sheet).queryByRole("alert")).toBeNull();
  });

  it("undoes the merge from the toast and the task comes back to review", async () => {
    const { user } = setup();
    await openReviewTask(user, /^Inicio/);
    await user.click(screen.getByRole("button", { name: "Aceptar cambios…" }));
    const sheet = await screen.findByRole("dialog", { name: "Aceptar cambios" });
    await user.click(await within(sheet).findByRole("button", { name: "Aceptar y unir" }));

    const toast = (await screen.findByText("Cambios integrados en main.")).closest(".toast") as HTMLElement;
    await user.click(within(toast).getByRole("button", { name: "Deshacer" }));
    expect(await screen.findByText(/Integración deshecha/)).toBeInTheDocument();
    const files = await screen.findByRole("list", { name: "Archivos cambiados" });
    expect(within(files).getByRole("button", { name: /^facturas\/impuestos\.py/ })).toBeInTheDocument();
  });

  it("explains why an undo is not safe, from the accepted task", async () => {
    const { api, user } = setup();
    await openReviewTask(user, /^Inicio/);
    await user.click(screen.getByRole("button", { name: "Aceptar cambios…" }));
    const sheet = await screen.findByRole("dialog", { name: "Aceptar cambios" });
    await user.click(await within(sheet).findByRole("button", { name: "Aceptar y unir" }));
    await screen.findByText(/ya se aceptó/);

    api.undoRefusal = "No se puede deshacer sin riesgo: ya hay commits nuevos después de la integración.";
    expect(screen.getByText(/Solo es posible si nada más cambió en main/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Deshacer la integración" }));
    expect(await screen.findByText(/ya hay commits nuevos después de la integración/)).toBeInTheDocument();
    expect(screen.getByText(/ya se aceptó/)).toBeInTheDocument();
  });

  it("shows every file one after another and moves through them with j / k", async () => {
    const { user } = setup();
    const files = await openReviewTask(user, /^Inicio/);
    // Every diff on one page, no checkbox to tick.
    for (const path of ["facturas/impuestos.py", "facturas/totales.py", "tests/test_facturas.py"]) {
      expect(screen.getByRole("table", { name: `Cambios en ${path}` })).toBeInTheDocument();
    }
    expect(within(files).queryByRole("checkbox")).toBeNull();

    const first = within(files).getByRole("button", { name: /^facturas\/impuestos\.py/ });
    expect(first).toHaveAttribute("aria-current", "true");
    first.focus();
    await user.keyboard("j");
    const second = within(files).getByRole("button", { name: /^facturas\/totales\.py/ });
    expect(second).toHaveAttribute("aria-current", "true");
    expect(second).toHaveFocus();
    await user.keyboard("j");
    await user.keyboard("j");
    expect(within(files).getByRole("button", { name: /^tests\/test_facturas\.py/ })).toHaveAttribute("aria-current", "true");
    await user.keyboard("k");
    expect(second).toHaveAttribute("aria-current", "true");

    // Typing in a field never moves the selection.
    await user.click(screen.getByLabelText("Responde o pide algo más"));
    await user.keyboard("j");
    expect(second).toHaveAttribute("aria-current", "true");

    // A file folds to one line and opens again.
    await user.click(screen.getByRole("button", { name: "Plegar facturas/totales.py" }));
    expect(screen.queryByRole("table", { name: "Cambios en facturas/totales.py" })).toBeNull();
    await user.click(screen.getByRole("button", { name: /Mostrar los cambios/ }));
    expect(screen.getByRole("table", { name: "Cambios en facturas/totales.py" })).toBeInTheDocument();
  });

  it("undoes one change and reverts a whole file in the task's copy, after asking", async () => {
    const { user, api } = setup();
    const files = await openReviewTask(user, /^Inicio/);
    const tax = screen.getByRole("region", { name: "facturas/impuestos.py" });
    await user.click(within(tax).getByRole("button", { name: "Deshacer" }));
    await user.click(within(tax).getByRole("button", { name: "¿Deshacer este cambio?" }));
    expect(await screen.findByText("Cambio deshecho en la copia de la tarea.")).toBeInTheDocument();
    await waitFor(() => expect(within(files).queryByRole("button", { name: /^facturas\/impuestos\.py/ })).toBeNull());

    const tests = screen.getByRole("region", { name: "tests/test_facturas.py" });
    await user.click(within(tests).getByRole("button", { name: "Revertir archivo" }));
    await user.click(within(tests).getByRole("button", { name: "¿Revertir el archivo?" }));
    expect(await screen.findByText("«tests/test_facturas.py» volvió a como estaba.")).toBeInTheDocument();
    expect((await api.taskDiff("s5")).map((f) => f.path)).toEqual(["facturas/totales.py"]);
  });

  it("after you answered the AI, shows only what it changed since, or all", async () => {
    const { user, api } = setup();
    const [tax, totals] = await api.taskDiff("s5");
    localStorage.setItem("hedy.lastLook.s5", JSON.stringify([tax, totals].map((f) => fileVersion(f!))));
    const files = await openReviewTask(user, /^Inicio/);
    expect(screen.getByText("La IA cambió 1 archivo desde tu última revisión.")).toBeInTheDocument();
    expect(within(files).getAllByRole("button", { name: /^(facturas|tests)\// })).toHaveLength(1);
    expect(screen.getByRole("table", { name: "Cambios en tests/test_facturas.py" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Todo (3)" }));
    expect(within(files).getAllByRole("button", { name: /^(facturas|tests)\// })).toHaveLength(3);
    // What did not change since is folded and says so.
    expect(screen.getAllByText("sin cambios desde tu revisión")).toHaveLength(2);
    expect(screen.queryByRole("table", { name: "Cambios en facturas/totales.py" })).toBeNull();
  });

  it("asks the AI to fix the failing tests from the accept sheet", async () => {
    const { api, user } = setup();
    const queue = vi.spyOn(api, "queueMessage");
    await openReviewTask(user, /^Inicio/);
    await user.click(screen.getByRole("button", { name: "Aceptar cambios…" }));
    const sheet = await screen.findByRole("dialog", { name: "Aceptar cambios" });
    await within(sheet).findByText(/Los últimos tests fallaron/);
    await user.click(within(sheet).getByRole("button", { name: "Pedir que arregle los tests" }));
    await waitFor(() =>
      expect(queue).toHaveBeenCalledWith("s5", "Los tests fallan. Arréglalos sin cambiar lo que comprueban."),
    );
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(api.commitMessages.has("s5")).toBe(false);
  });

  it("shows the folder's own uncommitted changes when no task is open, and offers a review as a new task", async () => {
    const { user } = setup();
    await user.click(await screen.findByRole("button", { name: /^hedy/ }, SLOW));
    await user.click(await screen.findByRole("button", { name: /^Panel lateral/ }, SLOW));
    const panel = await screen.findByRole("complementary", { name: "Cambios, archivos, terminal y vista previa" }, SLOW);
    await user.click(within(panel).getByRole("tab", { name: /^Cambios/ }));
    expect(await within(panel).findByText("Tu carpeta tiene 3 cambios sin commit.", undefined, SLOW)).toBeInTheDocument();
    expect(within(panel).queryByText(/Cuando pidas algo en modo/)).toBeNull();
    await user.click(await within(panel).findByRole("button", { name: "Revisa mis cambios sin commit" }, SLOW));
    // It fills the new task's composer (it never sends), in the mode that reads the folder.
    expect(screen.getByLabelText("Pídele algo a hedy")).toHaveValue("Revisa mis cambios sin commit y propón un mensaje de commit.");
    expect(screen.getByRole("combobox", { name: "Modo" })).toHaveTextContent("Solo preguntar");
  });

  it("works in English", async () => {
    const { user } = setup("en");
    await openReviewTask(user, /^Home/);
    expect(screen.getByRole("table", { name: "Changes in facturas/totales.py" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Accept changes…" }));
    const sheet = await screen.findByRole("dialog", { name: "Accept changes" });
    expect(await within(sheet).findByText("Files: 3")).toBeInTheDocument();
    expect(within(sheet).getByText(/The last tests failed: .*You can still merge\./)).toBeInTheDocument();
    expect(within(sheet).getByLabelText("Commit message")).toBeInTheDocument();
    await user.click(within(sheet).getByRole("button", { name: "Accept and merge" }));
    const toast = (await screen.findByText("Changes merged into main.")).closest(".toast") as HTMLElement;
    await user.click(within(toast).getByRole("button", { name: "Undo" }));
    await waitFor(() => expect(screen.getByText(/Merge undone/)).toBeInTheDocument());
  });
});
