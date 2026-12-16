// WPS may construct its own index page and execute only main.js.
EqnTideModules.register("main", "toggle");

function EqnTideTrace(event, control) {
  try {
    var id = control && (control.Id || control.id);
    var name = typeof id === "string" && /^btn[A-Za-z]+$/.test(id) ? id : "";
    console.log("[EqnTide] " + event + " " + name);
  } catch (_) {}
}

function OnAddinLoad(ribbonUI) {
  EqnTideTrace("load");
  try {
    hostOnAddinLoad(ribbonUI);
    EqnTideTrace("ready");
    return true;
  } catch (_) {
    EqnTideTrace("initialization failed");
    return false;
  }
}

function EqnTideEnabled(control) {
  EqnTideTrace("enabled", control);
  return true;
}

function GetImage(control) {
  EqnTideTrace("image", control);
  return hostGetImage({ Id: control && (control.Id || control.id) });
}

function OnAction(control) {
  EqnTideTrace("click", control);
  return hostOnAction({ Id: control && (control.Id || control.id) });
}
