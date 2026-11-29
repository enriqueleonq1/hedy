import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient } from "@tanstack/react-query";

import { App } from "../App";
import { OVERVIEW_KEY } from "../api/context";
import { MockApi } from "../api/MockApi";
import { VPN_KEY } from "../api/vpn";

vi.mock("./Terminal/TerminalView", () => ({ TerminalView: () => null }));

const sidebar = () => screen.getByRole("complementary", { name: "Navegación" });

describe("The sidebar's VPN", () => {
  afterEach(() => history.replaceState(null, "", "#"));

  it("shows only while an account asks for a VPN, on or off, and folds into the rail", async () => {
    const api = MockApi.withSampleData();
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(<App api={api} queryClient={client} />);
    const user = userEvent.setup();
    await screen.findByRole("heading", { name: /¡Hola, Alex!/ });
    // What the 3-second poll would bring, now.
    const poll = () => act(() => Promise.all([client.invalidateQueries({ queryKey: VPN_KEY }), client.invalidateQueries({ queryKey: OVERVIEW_KEY })]));
    await poll();
    expect(within(sidebar()).queryByText("VPN activa")).toBeNull();
    expect(within(sidebar()).queryByText("Sin VPN")).toBeNull();

    await api.setAccountVpn("kimi", true);
    await poll();
    expect(await within(sidebar()).findByText("VPN activa")).toBeInTheDocument();
    expect(within(sidebar()).getByText("wg-vpn0")).toBeInTheDocument();

    api.vpn = { active: false, interface: "wlan0" };
    await poll();
    expect(await within(sidebar()).findByText("Sin VPN")).toBeInTheDocument();
    expect(within(sidebar()).getByText("Kimi no trabajará")).toBeInTheDocument();

    await api.setAccountVpn("chatgpt", true);
    await poll();
    expect(await within(sidebar()).findByText("ChatGPT y 1 más no trabajarán")).toBeInTheDocument();

    // Folded: the shield alone, its words in the accessible name.
    await user.click(within(sidebar()).getByRole("button", { name: "Contraer la barra lateral" }));
    expect(within(sidebar()).getByRole("img", { name: "Sin VPN · ChatGPT y 1 más no trabajarán" })).toBeInTheDocument();
  });
});
