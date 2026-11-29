import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient } from "@tanstack/react-query";

import { App } from "../../App";
import { MockApi } from "../../api/MockApi";

vi.mock("../../components/Terminal/TerminalView", () => ({ TerminalView: () => null }));

async function openAccounts(api = MockApi.withSampleData()) {
  history.replaceState(null, "", "#accounts");
  render(<App api={api} queryClient={new QueryClient({ defaultOptions: { queries: { retry: false } } })} />);
  const user = userEvent.setup();
  await screen.findByRole("heading", { level: 1, name: "Cuentas" });
  return { api, user };
}

describe("«Usar solo con VPN» on an account's card", () => {
  afterEach(() => history.replaceState(null, "", "#"));

  it("marks the account through setAccountVpn and then says how the VPN is now", async () => {
    const { api, user } = await openAccounts();
    const setVpn = vi.spyOn(api, "setAccountVpn");
    const kimi = screen.getByRole("article", { name: "Kimi" });
    // An API key names the provider Hedy will not call; a subscription says it generically.
    expect(within(kimi).getByText("Sin una VPN activa, esta cuenta no trabaja y Hedy no llama a Kimi.")).toBeInTheDocument();
    expect(
      within(screen.getByRole("article", { name: "Claude personal" })).getByText("Sin una VPN activa, esta cuenta no trabaja."),
    ).toBeInTheDocument();
    const toggle = within(kimi).getByRole("switch", { name: "Usar Kimi solo con VPN" });
    expect(toggle).toHaveAttribute("aria-checked", "false");
    expect(within(kimi).queryByText(/^VPN activa/)).toBeNull();

    await user.click(toggle);
    expect(setVpn).toHaveBeenCalledWith("kimi", true);
    await waitFor(() => expect(within(kimi).getByRole("switch", { name: "Usar Kimi solo con VPN" })).toHaveAttribute("aria-checked", "true"));
    expect(await within(kimi).findByText("VPN activa · wg-vpn0")).toBeInTheDocument();

    await user.click(within(kimi).getByRole("switch", { name: "Usar Kimi solo con VPN" }));
    expect(setVpn).toHaveBeenLastCalledWith("kimi", false);
    await waitFor(() => expect(within(kimi).queryByText(/^VPN activa/)).toBeNull());
  });

  it("warns when the marked account's VPN is off, with the interface traffic leaves by", async () => {
    const api = MockApi.withSampleData();
    await api.setAccountVpn("kimi", true);
    api.vpn = { active: false, interface: "wlan0" };
    await openAccounts(api);
    const kimi = screen.getByRole("article", { name: "Kimi" });
    expect(await within(kimi).findByText("Sin VPN ahora · sale por wlan0")).toHaveClass("account-vpn__state--off");
  });
});
