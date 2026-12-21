#!/bin/bash
# Проверка пакета в чистой системе с виртуальным монитором.
#
# Внутри контейнера: /packages — папка с пакетом, /check — снимки и проект.
# Запускает её build.sh.
set -euo pipefail

apt-get install --yes --no-install-recommends /packages/reaforge_*.deb > install.log 2>&1 \
  || { tail -20 install.log; exit 1; }
echo "✓ пакет поставился вместе с библиотеками"

export DISPLAY=:99 HOME=/tmp/home LANG=C.UTF-8 REAFORGE_DATA=/tmp/home/data
# Песочнице движка страниц нужны права, которых у контейнера нет.
export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 WEBKIT_DISABLE_COMPOSITING_MODE=1
mkdir -p "$REAFORGE_DATA"
echo '{"language": "russian"}' > "$REAFORGE_DATA/settings.json"
Xvfb "$DISPLAY" -screen 0 1400x860x24 &
sleep 1
eval "$(dbus-launch --sh-syntax)"
openbox &

cp /themes/atrium.reaforge.json theme.reaforge.json
reaforge "$PWD/theme.reaforge.json" > program.log 2>&1 &
program=$!

# Ждёт, пока команда не ответит «да».
until_ok() {
  for _ in $(seq 100); do "$@" > /dev/null 2>&1 && return; sleep 0.2; done
  echo "✗ не дождались: $*"; cat program.log; import -window root failed.png; exit 1
}
window() { xdotool search --onlyvisible --name ReaForge; }
until_ok window
window=$(window | head -1)
xprop -id "$window" WM_CLASS _NET_WM_NAME
xdotool windowactivate --sync "$window" windowsize --sync "$window" 1360 820

# Тёмная тема «Атриум»: пока страница не нарисована, цветов в окне немного.
painted() { [ "$(import -window "$window" png:- | identify -format %k png:-)" -gt 300 ]; }
until_ok painted
sleep 1
import -window "$window" window.png
echo "✓ окно открылось и нарисовалось"

# Ctrl+A выделяет элементы панели, стрелка сдвигает их, Ctrl+S сохраняет. Нажатия
# идут от виртуальной клавиатуры: присланные самому окну движок не принимает.
before=$(md5sum < theme.reaforge.json)
xdotool key ctrl+a
sleep 0.3
xdotool key Down
sleep 0.3
import -window "$window" moved.png
xdotool key ctrl+s
saved() { [ "$(md5sum < theme.reaforge.json)" != "$before" ]; }
until_ok saved
echo "✓ клавиши меняют проект, правка сохранена в файл"

kill -0 "$program"
xdotool windowclose "$window"
until_ok bash -c "! kill -0 $program"
echo "✓ окно закрылось"

apt-get remove --yes reaforge > remove.log 2>&1
[ ! -e /usr/bin/reaforge ] && [ -e "$REAFORGE_DATA/settings.json" ]
echo "✓ пакет удалился, настройки остались"
