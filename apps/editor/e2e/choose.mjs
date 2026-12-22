// Ответ системному окну выбора файла. Playwright его не видит: это окно Windows, а
// не страница. Поэтому путь вписывается в его поле обычными сообщениями, как
// делают программы чтения с экрана. Чужие окна не трогаются: окно ищется по
// номеру процесса.
import { execFile } from "node:child_process";
import { promisify } from "node:util";

const run = promisify(execFile);
const TIMEOUT = 20_000;

const SCRIPT = String.raw`
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Chooser {
  delegate bool Each(IntPtr window, IntPtr data);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr data);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Each each, IntPtr data);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder name, int size);
  [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr window);
  [DllImport("user32.dll")] static extern IntPtr GetDlgItem(IntPtr dialog, int id);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr first, string text);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr window, uint message, IntPtr first, IntPtr second);
  const uint SetText = 0x000C, Click = 0x00F5;
  const int Open = 1, OpenName = 1148, SaveName = 1001;
  static string Kind(IntPtr window) {
    var name = new StringBuilder(64);
    GetClassName(window, name, name.Capacity);
    return name.ToString();
  }
  public static IntPtr Dialog(uint process) {
    var found = IntPtr.Zero;
    EnumWindows((window, data) => {
      uint owner;
      GetWindowThreadProcessId(window, out owner);
      if (owner == process && Kind(window) == "#32770" && Field(window) != IntPtr.Zero) found = window;
      return found == IntPtr.Zero;
    }, IntPtr.Zero);
    return found;
  }
  static IntPtr Field(IntPtr dialog) {
    var found = IntPtr.Zero;
    EnumChildWindows(dialog, (window, data) => {
      int id = GetDlgCtrlID(window);
      if (Kind(window) == "Edit" && (id == OpenName || id == SaveName)) found = window;
      return found == IntPtr.Zero;
    }, IntPtr.Zero);
    return found;
  }
  public static void Answer(IntPtr dialog, string text) {
    SendMessage(Field(dialog), SetText, IntPtr.Zero, text);
    PostMessage(GetDlgItem(dialog, Open), Click, IntPtr.Zero, IntPtr.Zero);
  }
}
'@
function Wait-Until([scriptblock]$check, [string]$failure) {
  foreach ($attempt in 1..60) {
    if (& $check) { return }
    Start-Sleep -Milliseconds 100
  }
  throw $failure
}
$process = [uint32]$env:CHOOSER_PROCESS
Wait-Until { [Chooser]::Dialog($process) -ne [IntPtr]::Zero } 'no dialog'
$dialog = [Chooser]::Dialog($process)
# Окно ещё заполняет список папки и может затереть вписанное раньше времени.
Start-Sleep -Milliseconds 300
foreach ($answer in ($env:CHOOSER_ANSWERS | ConvertFrom-Json)) {
  if ([Chooser]::Dialog($process) -eq [IntPtr]::Zero) { break }
  [Chooser]::Answer($dialog, $answer)
  Start-Sleep -Milliseconds 700
}
Wait-Until { [Chooser]::Dialog($process) -eq [IntPtr]::Zero } 'the dialog is still open'
`;

/**
 * Дожидается окна выбора и отвечает ему.
 * @param {number} pid процесс редактора
 * @param {string[]} answers полный путь, либо папка и затем имена в кавычках
 */
export async function chooseFile(pid, ...answers) {
  // Сценарий содержит русские пояснения: так они не зависят от кодовой страницы.
  const encoded = Buffer.from(SCRIPT, "utf16le").toString("base64");
  await run("powershell.exe", ["-NoProfile", "-NonInteractive", "-EncodedCommand", encoded], {
    timeout: TIMEOUT,
    windowsHide: true,
    env: { ...process.env, CHOOSER_PROCESS: String(pid), CHOOSER_ANSWERS: JSON.stringify(answers) },
  });
}
