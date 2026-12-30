export const SHELL = "shell";
export const PTY = "pty";
export const SUBAGENT = "subagent";

export function elapsed(started) {
  if (!started) {
    return "";
  }
  const total = Math.max(0, Math.floor((Date.now() - started) / 1000));
  const minutes = Math.floor(total / 60);
  const seconds = total % 60;
  return minutes + ":" + (seconds < 10 ? "0" + seconds : String(seconds));
}

export function flatten(value) {
  return String(value == null ? "" : value).replace(/\s+/g, " ").trim();
}

export function truncate(value, max) {
  const flat = flatten(value);
  if (flat.length <= max) {
    return flat;
  }
  return max <= 1 ? flat.slice(0, 1) : flat.slice(0, max - 1) + "…";
}

export function tailLines(text, count) {
  const lines = String(text == null ? "" : text)
    .split(/\r?\n/)
    .filter(function (line) {
      return line.trim().length > 0;
    });
  return lines.slice(-count);
}

export function rowsFromShells(shells, logFor) {
  const out = [];
  for (let index = 0; index < shells.length; index += 1) {
    const shell = shells[index];
    out.push({
      key: SHELL + ":" + shell.id,
      kind: SHELL,
      id: shell.id,
      sessionID: shell.metadata && shell.metadata.sessionID,
      command: shell.command,
      started: shell.time && shell.time.started,
      text: logFor(shell.id),
    });
  }
  return out;
}

export function rowsFromSessions(sessions, statusOf) {
  const out = [];
  for (let index = 0; index < sessions.length; index += 1) {
    const session = sessions[index];
    if (!session.parentID || statusOf(session.id) !== "running") {
      continue;
    }
    out.push({
      key: SUBAGENT + ":" + session.id,
      kind: SUBAGENT,
      id: session.id,
      sessionID: session.id,
      command: session.title || session.agent || "subagent",
      started: session.time && session.time.created,
      text: session.agent ? "agent " + session.agent : "",
    });
  }
  return out;
}

export function rowsFromPtys(ptys, startFor) {
  const out = [];
  for (let index = 0; index < ptys.length; index += 1) {
    const pty = ptys[index];
    if (pty.status !== "running") {
      continue;
    }
    out.push({
      key: PTY + ":" + pty.id,
      kind: PTY,
      id: pty.id,
      sessionID: undefined,
      command: pty.title || pty.command,
      started: startFor(pty.id),
      text: flatten(pty.command) + " " + (pty.args || []).join(" "),
    });
  }
  return out;
}
