import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient } from "@tanstack/react-query";

import { App } from "../../App";
import { MockApi } from "../../api/MockApi";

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

  it("moves through files with j / k and counts the ones marked reviewed", async () => {
    const { user } = setup();
    const files = await openReviewTask(user, /^Inicio/);
    expect(screen.getByText("0 de 3 vistos")).toBeInTheDocument();

    const first = within(files).getByRole("button", { name: /^facturas\/impuestos\.py/ });
    expect(first).toHaveAttribute("aria-current", "true");
    first.focus();
    await user.keyboard("j");
    const second = within(files).getByRole("button", { name: /^facturas\/totales\.py/ });
    expect(second).toHaveAttribute("aria-current", "true");
    expect(second).toHaveFocus();
    expect(screen.getByRole("table", { name: "Cambios en facturas/totales.py" })).toBeInTheDocument();
    await user.keyboard("j");
    await user.keyboard("j");
    expect(within(files).getByRole("button", { name: /^tests\/test_facturas\.py/ })).toHaveAttribute("aria-current", "true");
    await user.keyboard("k");
    expect(second).toHaveAttribute("aria-current", "true");

    await user.click(within(files).getByRole("checkbox", { name: "Marcar facturas/impuestos.py como visto" }));
    expect(screen.getByText("1 de 3 vistos")).toBeInTheDocument();
    expect(within(files).getByRole("button", { name: /^facturas\/impuestos\.py.*, visto/ })).toBeInTheDocument();

    // Typing in a field never moves the selection.
    await user.click(screen.getByLabelText("Responde o pide algo más"));
    await user.keyboard("j");
    await user.keyboard("v");
    expect(second).toHaveAttribute("aria-current", "true");
    expect(screen.getByText("1 de 3 vistos")).toBeInTheDocument();
  });

  it("marks a file seen and goes to the next one not seen, with the button or V, and undoes it", async () => {
    const { user } = setup();
    const files = await openReviewTask(user, /^Inicio/);
    const first = within(files).getByRole("button", { name: /^facturas\/impuestos\.py/ });
    const second = within(files).getByRole("button", { name: /^facturas\/totales\.py/ });
    const third = within(files).getByRole("button", { name: /^tests\/test_facturas\.py/ });
    // The second file was seen already: "Visto y siguiente" skips it.
    await user.click(within(files).getByRole("checkbox", { name: "Marcar facturas/totales.py como visto" }));
    expect(first).toHaveAttribute("aria-current", "true");

    const next = screen.getByRole("button", { name: "Visto y siguiente" });
    expect(next).toHaveAttribute("aria-keyshortcuts", "V");
    await user.click(next);
    expect(screen.getByText("2 de 3 vistos")).toBeInTheDocument();
    expect(third).toHaveAttribute("aria-current", "true");
    expect(screen.getByRole("table", { name: "Cambios en tests/test_facturas.py" })).toBeInTheDocument();

    // The v key does the same; with every file seen, the selection stays.
    third.focus();
    await user.keyboard("v");
    expect(screen.getByText("Todo visto")).toBeInTheDocument();
    expect(third).toHaveAttribute("aria-current", "true");
    expect(within(files).getByRole("button", { name: /^tests\/test_facturas\.py.*, visto/ })).toBeInTheDocument();

    // Once seen, the header offers to unmark it.
    expect(screen.queryByRole("button", { name: "Visto y siguiente" })).toBeNull();
    await user.click(screen.getByRole("button", { name: "Visto · quitar" }));
    expect(screen.getByText("2 de 3 vistos")).toBeInTheDocument();
    expect(within(files).getByRole("checkbox", { name: "Marcar tests/test_facturas.py como visto" })).not.toBeChecked();
    expect(screen.getByRole("button", { name: "Visto y siguiente" })).toBeInTheDocument();
    expect(second).not.toHaveAttribute("aria-current", "true");
  });

  it("leaves v alone on a file's checkbox, and takes V too elsewhere", async () => {
    const { user } = setup();
    const files = await openReviewTask(user, /^Inicio/);
    const first = within(files).getByRole("button", { name: /^facturas\/impuestos\.py/ });
    expect(first).toHaveAttribute("aria-current", "true");
    // On another file's checkbox, v does not mark the file on screen.
    within(files).getByRole("checkbox", { name: "Marcar facturas/totales.py como visto" }).focus();
    await user.keyboard("v");
    expect(screen.getByText("0 de 3 vistos")).toBeInTheDocument();
    expect(first).toHaveAttribute("aria-current", "true");
    expect(within(files).getByRole("checkbox", { name: "Marcar facturas/impuestos.py como visto" })).not.toBeChecked();

    // Elsewhere, with Shift (or Caps Lock), it does.
    first.focus();
    await user.keyboard("V");
    expect(screen.getByText("1 de 3 vistos")).toBeInTheDocument();
    expect(within(files).getByRole("checkbox", { name: "Marcar facturas/impuestos.py como visto" })).toBeChecked();
    expect(within(files).getByRole("button", { name: /^facturas\/totales\.py/ })).toHaveAttribute("aria-current", "true");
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
    expect(screen.getByText("0 of 3 viewed")).toBeInTheDocument();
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
