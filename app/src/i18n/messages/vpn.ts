// Accounts that only work through a VPN (docs/decisions.md §63): the account
// card's switch, the sidebar's indicator, the composer's block and the card a
// task shows when the VPN drops.

const es = {
  "vpn.card.label": "Usar solo con VPN",
  "vpn.card.switch": "Usar {name} solo con VPN",
  "vpn.card.hint": "Sin una VPN activa, esta cuenta no trabaja.",
  "vpn.card.hintApi": "Sin una VPN activa, esta cuenta no trabaja y Hedy no llama a {provider}.",
  "vpn.card.active": "VPN activa · {iface}",
  "vpn.card.activeBare": "VPN activa",
  "vpn.card.inactive": "Sin VPN ahora · sale por {iface}",
  "vpn.card.inactiveBare": "Sin VPN ahora",
  "vpn.side.active": "VPN activa",
  "vpn.side.inactive": "Sin VPN",
  "vpn.side.wontWork": "{name} no trabajará",
  "vpn.side.wontWorkMany": "{name} y {n} más no trabajarán",
  "vpn.blocked.title": "{name} solo trabaja con VPN",
  "vpn.blocked.text": "No detecto ninguna VPN activa. Actívala y vuelve a intentarlo: tu mensaje sigue aquí.",
  "vpn.blocked.retry": "Reintentar",
  "vpn.blocked.textEmpty": "No detecto ninguna VPN activa. Actívala y vuelve a intentarlo.",
  "vpn.ok.whole": "Toda la tarea irá por VPN: {name} la pide. Activa: {iface}.",
  "vpn.ok.wholeBare": "Toda la tarea irá por VPN: {name} la pide.",
  "vpn.ok.one": "{name} trabaja solo con VPN. Activa: {iface}.",
  "vpn.ok.oneBare": "{name} trabaja solo con VPN.",
  "vpn.lost.title": "La VPN se cayó: me detuve",
  "vpn.lost.text":
    "Iba a llamar a {account} y tu conexión ya no salía por la VPN, así que no envié nada. Lo hecho hasta aquí se conserva.",
  "vpn.lost.resume": "Seguir con VPN",
  "vpn.lost.resumePrompt": "Sigue donde te quedaste.",
  "vpn.lost.changes": "Ver cambios",
  "vpn.lost.stillOff": "No detecto ninguna VPN activa. Actívala y vuelve a intentarlo.",
  "vpn.announce": "La VPN se cayó y la tarea se detuvo.",
};

const en: Record<keyof typeof es, string> = {
  "vpn.card.label": "Use only with a VPN",
  "vpn.card.switch": "Use {name} only with a VPN",
  "vpn.card.hint": "Without an active VPN, this account doesn't work.",
  "vpn.card.hintApi": "Without an active VPN, this account doesn't work and Hedy doesn't call {provider}.",
  "vpn.card.active": "VPN on · {iface}",
  "vpn.card.activeBare": "VPN on",
  "vpn.card.inactive": "No VPN right now · traffic leaves through {iface}",
  "vpn.card.inactiveBare": "No VPN right now",
  "vpn.side.active": "VPN on",
  "vpn.side.inactive": "No VPN",
  "vpn.side.wontWork": "{name} won't work",
  "vpn.side.wontWorkMany": "{name} and {n} more won't work",
  "vpn.blocked.title": "{name} only works with a VPN",
  "vpn.blocked.text": "I can't detect any active VPN. Turn it on and try again: your message is still here.",
  "vpn.blocked.retry": "Retry",
  "vpn.blocked.textEmpty": "I can't detect any active VPN. Turn it on and try again.",
  "vpn.ok.whole": "The whole task will go through the VPN: {name} asks for it. Active: {iface}.",
  "vpn.ok.wholeBare": "The whole task will go through the VPN: {name} asks for it.",
  "vpn.ok.one": "{name} only works with a VPN. Active: {iface}.",
  "vpn.ok.oneBare": "{name} only works with a VPN.",
  "vpn.lost.title": "The VPN dropped: I stopped",
  "vpn.lost.text":
    "I was about to call {account} and your connection no longer went through the VPN, so I sent nothing. What's done so far is kept.",
  "vpn.lost.resume": "Continue with VPN",
  "vpn.lost.resumePrompt": "Pick up where you left off.",
  "vpn.lost.changes": "See changes",
  "vpn.lost.stillOff": "I can't detect any active VPN. Turn it on and try again.",
  "vpn.announce": "The VPN dropped and the task stopped.",
};

export default { es, en };
