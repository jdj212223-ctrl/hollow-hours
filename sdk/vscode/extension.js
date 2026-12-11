// Hollow Hours SDK for VS Code: runs hh-sdk in a terminal in the mod's folder.
const vscode = require("vscode");

function run(args) {
  const sdk = vscode.workspace.getConfiguration("hollowHours").get("sdkPath") || "hh-sdk";
  const folder = vscode.workspace.workspaceFolders && vscode.workspace.workspaceFolders[0];
  const t = vscode.window.terminals.find((x) => x.name === "Hollow Hours") ||
    vscode.window.createTerminal({ name: "Hollow Hours", cwd: folder ? folder.uri.fsPath : undefined });
  t.show();
  const q = (s) => (/^[\w.\/-]+$/.test(s) ? s : JSON.stringify(s));
  t.sendText([q(sdk), ...args.map(q)].join(" "));
}

function activate(context) {
  const add = (id, fn) => context.subscriptions.push(vscode.commands.registerCommand(id, fn));
  add("hollowHours.check", () => run(["check"]));
  add("hollowHours.play", () => run(["play"]));
  add("hollowHours.pack", () => run(["pack"]));
  add("hollowHours.new", async () => {
    const name = await vscode.window.showInputBox({ prompt: "The mod's name", placeHolder: "Moth Night" });
    if (!name) return;
    const kind = await vscode.window.showQuickPick(["rules", "map", "script"], { placeHolder: "What kind of mod?" });
    run(["new", name, ...(kind && kind !== "rules" ? ["--" + kind] : [])]);
  });
}

function deactivate() {}
module.exports = { activate, deactivate };
