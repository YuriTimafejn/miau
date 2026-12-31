# Example mod in Python: after fifty minutes with the cat awake, it asks for a break.
# The cat sleeps when nobody types, so its sleep starts the count again.
# Events it does not know are ignored, so that newer versions of MiAu can add some.

import extism

MINUTES_BEFORE_A_BREAK = 50
BREAK_TIME = {
    "pt": "Hora de uma pausa!",
    "en": "Time for a break!",
    "es": "¡Hora de un descanso!",
    "it": "È ora di una pausa!",
    "fr": "C'est l'heure d'une pause !",
}


@extism.plugin_fn
def on_event():
    kind = extism.input_json()["kind"]
    if kind == "sleep":
        remember(0)
    if kind != "minute":
        return

    # Extism keeps these values while the mod is loaded.
    minutes = int(extism.Var.get_str("minutes") or 0) + 1
    if minutes < MINUTES_BEFORE_A_BREAK:
        remember(minutes)
        return

    remember(0)
    extism.output_json([{"kind": "say", "text": BREAK_TIME}])


def remember(minutes):
    extism.Var.set("minutes", str(minutes))
