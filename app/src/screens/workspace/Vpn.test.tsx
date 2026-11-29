import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient } from "@tanstack/react-query";

import { App } from "../../App";
import { MockApi } from "../../api/MockApi";

vi.mock("../../components/Terminal/TerminalView", () => ({ TerminalView: () => null }));

const SLOW = { timeout: 8000 };
const HEDY = "/code/hedy";
const NO_VPN = "DeepSeek solo trabaja con VPN y no detecto ninguna activa. Actívala y vuelve a intentarlo.";

/** hedy with Claude planning and a DeepSeek key, marked «solo con VPN», implementing. */
async function mixedProject(vpnOn: boolean) {
  const api = await MockApi.withSampleData().withSampleVpn();
  api.delayMs = 0;
  if (!vpnOn) api.vpn = { active: false, interface: "wlan0" };
  return api;
}

function open(api: MockApi, hash: string) {
  history.replaceState(null, "", hash);
  render(<App api={api} queryClient={new QueryClient({ defaultOptions: { queries: { retry: false } } })} />);
  return userEvent.setup();
}

describe("A task that needs a VPN", () => {
  afterEach(() => history.replaceState(null, "", "#"));

  it("holds a new task of a Claude + DeepSeek project while there is no VPN, keeping the draft", async () => {
    const api = await mixedProject(false);
    const start = vi.spyOn(api, "startTask");
    const user = open(api, `#p=${encodeURIComponent(HEDY)}`);
    const alert = await screen.findByRole("alert", undefined, SLOW);
    expect(within(alert).getByText("DeepSeek solo trabaja con VPN")).toBeInTheDocument();
    expect(within(alert).getByText("No detecto ninguna VPN activa. Actívala y vuelve a intentarlo.")).toBeInTheDocument();

    const input = screen.getByLabelText("Pídele algo a hedy");
    await user.type(input, "Agrega un recordatorio 24 horas antes");
    // Once something is written, it says the message waits.
    expect(
      within(alert).getByText("No detecto ninguna VPN activa. Actívala y vuelve a intentarlo: tu mensaje sigue aquí."),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Enviar" })).toBeDisabled();
    await user.keyboard("{Enter}");
    await user.keyboard("{Control>}{Enter}{/Control}");
    expect(start).not.toHaveBeenCalled();
    expect(input).toHaveValue("Agrega un recordatorio 24 horas antes");

    // The VPN comes back: «Reintentar» asks again, the block goes and the line under says why.
    api.vpn = { active: true, interface: "wg-vpn0" };
    await user.click(within(alert).getByRole("button", { name: "Reintentar" }));
    await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
    expect(screen.getByText("Toda la tarea irá por VPN: DeepSeek la pide. Activa: wg-vpn0.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Enviar" }));
    await waitFor(() => expect(start).toHaveBeenCalledTimes(1));
  });

  it("says the account itself works only with a VPN when it is the composer's own", async () => {
    const api = MockApi.withSampleData();
    await api.setAccountVpn("claude-personal", true);
    open(api, `#p=${encodeURIComponent(HEDY)}`);
    expect(await screen.findByText("Claude personal trabaja solo con VPN. Activa: wg-vpn0.", undefined, SLOW)).toBeInTheDocument();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("is refused by the backend (the mock) when started without a VPN", async () => {
    const api = await mixedProject(false);
    await expect(
      api.startTask({ project: HEDY, prompt: "Hola", mode: "project", model: null, planFirst: false }),
    ).rejects.toBe(NO_VPN);
  });

  it("stops when the VPN drops and goes on with «Seguir con VPN» once it is back", async () => {
    const api = await mixedProject(true);
    const task = await api.startTask({ project: HEDY, prompt: "Agrega un recordatorio", mode: "project", model: null, planFirst: false });
    const user = open(api, `#p=${encodeURIComponent(HEDY)}&t=${task.id}`);
    await screen.findByRole("heading", { level: 1, name: "Agrega un recordatorio" }, SLOW);
    act(() => api.simulateVpnLost(task.id));

    const card = await screen.findByRole("region", { name: "La VPN se cayó: me detuve" }, SLOW);
    expect(
      within(card).getByText(
        "Iba a llamar a DeepSeek y tu conexión ya no salía por la VPN, así que no envié nada. Lo hecho hasta aquí se conserva.",
      ),
    ).toBeInTheDocument();
    // Stopped like a limit stops a task: paused, not ready.
    const title = screen.getByRole("heading", { level: 1, name: "Agrega un recordatorio" }).parentElement!;
    expect(await within(title).findByText("En pausa")).toBeInTheDocument();
    expect(within(card).getByRole("button", { name: "Ver cambios" })).toBeInTheDocument();

    // Still no VPN: it says so here and sends nothing.
    const queue = vi.spyOn(api, "queueMessage");
    await user.click(within(card).getByRole("button", { name: "Seguir con VPN" }));
    expect(await within(card).findByRole("alert")).toHaveTextContent("No detecto ninguna VPN activa. Actívala y vuelve a intentarlo.");
    expect(queue).not.toHaveBeenCalled();

    api.vpn = { active: true, interface: "wg-vpn0" };
    await user.click(within(card).getByRole("button", { name: "Seguir con VPN" }));
    await waitFor(() => expect(queue).toHaveBeenCalledWith(task.id, "Sigue donde te quedaste."));
    expect(await screen.findByText("Sigue donde te quedaste.", { selector: ".bubble" })).toBeInTheDocument();
    await waitFor(() => expect(within(card).queryByRole("button", { name: "Seguir con VPN" })).toBeNull());
  });
});
