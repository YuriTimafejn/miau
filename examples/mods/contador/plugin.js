// Example mod in JavaScript: every hundred keys the cat celebrates.
// It learns that a key was pressed, never which one.
// Events it does not know are ignored, so that newer versions of MiAu can add some.

const STEP = 100;

function on_event() {
  const event = JSON.parse(Host.inputString());
  if (event.kind !== "tap") return;

  // Extism keeps these values while the mod is loaded.
  const keys = Number(Var.getString("keys") || 0) + 1;
  Var.set("keys", String(keys));
  if (keys % STEP !== 0) return;

  Host.outputString(
    JSON.stringify([{ kind: "hearts" }, { kind: "say", text: cheer(keys) }]),
  );
}

function cheer(keys) {
  return {
    pt: `Já são ${keys} teclas!`,
    en: `${keys} keys already!`,
    es: `¡Ya son ${keys} teclas!`,
    it: `Già ${keys} tasti!`,
    fr: `Déjà ${keys} touches !`,
  };
}

module.exports = { on_event };
