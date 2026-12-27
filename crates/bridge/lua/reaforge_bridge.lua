-- Мост ReaForge: выполняет один запрос редактора и завершается.
-- Редактор передаёт этот файл открытому REAPER, поэтому ставить и держать
-- запущенным ничего не нужно.

local SEPARATOR = package.config:sub(1, 1)

local function read_fields(path)
  local file = io.open(path, "rb")
  if not file then return nil end
  local fields = {}
  for line in file:lines() do
    local key, value = line:match("^(%w+)=(.-)\r?$")
    if key then fields[key] = value end
  end
  file:close()
  return fields
end

-- Ответ появляется под своим именем уже дописанным.
local function write_answer(dir, id, lines)
  local path = dir .. SEPARATOR .. "result-" .. id
  local file = assert(io.open(path .. ".tmp", "wb"))
  file:write(table.concat(lines, "\n"), "\nend=1\n")
  file:close()
  assert(os.rename(path .. ".tmp", path .. ".txt"))
end

local function same_path(a, b)
  local function plain(path) return path:gsub("\\", "/"):lower() end
  return plain(a) == plain(b)
end

-- OpenColorThemeFile отвечает true и на несуществующий файл, молча включая
-- другую тему, поэтому файл и итог проверяются отдельно.
local function open_theme(path)
  if not reaper.file_exists(path) then error("файл темы не найден: " .. path, 0) end
  reaper.OpenColorThemeFile(path)
  local current = reaper.GetLastColorThemeFile()
  if not same_path(current, path) then error("REAPER включил другую тему: " .. current, 0) end
end

-- Шаги настроек вида: «v:имя:значение» — настройка REAPER, «t:номер:0|1» —
-- действие-переключатель, «p:номер:группа» — одно действие из группы, в которой
-- включено всегда одно.
local function read_steps(text)
  local steps = {}
  for kind, name, value in text:gmatch("(%a):([^:;]+):([^;]*)") do
    steps[#steps + 1] = { kind = kind, name = name, value = value }
  end
  return steps
end

local function state_of(action)
  local state = reaper.GetToggleCommandState(tonumber(action) or 0)
  if state < 0 then error("REAPER не знает действие " .. action, 0) end
  return state
end

-- Нынешнее значение того, что меняет шаг. Сначала проверяются все шаги: если
-- REAPER чего-то не знает, не меняется ничего.
local function current(step)
  if step.kind == "v" then
    local known, value = reaper.get_config_var_string(step.name)
    if not known then error("REAPER не знает настройку " .. step.name, 0) end
    return value
  elseif step.kind == "t" then
    return tostring(state_of(step.name))
  elseif step.kind == "p" then
    state_of(step.name)
    -- Включённое действие группы; пусто, если REAPER сейчас не в одном из них.
    local chosen = ""
    for action in step.value:gmatch("%d+") do
      if state_of(action) == 1 then chosen = action end
    end
    return chosen
  end
  error("непонятный шаг " .. step.kind, 0)
end

-- Значение, к которому ведёт шаг: у действия из группы это оно само.
local function wanted(step)
  return step.kind == "p" and step.name or step.value
end

-- Числа REAPER хранит подробнее, чем их пишут: 1 и 1.00000000000000 — одно и то же.
local function same(a, b)
  return a == b or (tonumber(a) ~= nil and tonumber(a) == tonumber(b))
end

-- Шаг, который вернёт прежнее значение. У действия из группы его нет, если
-- прежде не было включено ни одно.
local function back(step, before)
  if step.kind == "p" then
    return before ~= "" and ("p:" .. before .. ":" .. step.value) or nil
  end
  return step.kind .. ":" .. step.name .. ":" .. before
end

-- Доводит настройки вида до нужных значений. Возвращает шаги, которые вернут
-- прежние: в них только то, что на самом деле изменилось.
local function set_view(text)
  local steps = read_steps(text)
  local before = {}
  for index, step in ipairs(steps) do before[index] = current(step) end
  local undo = {}
  for index, step in ipairs(steps) do
    if not same(before[index], wanted(step)) then
      if step.kind ~= "v" then
        reaper.Main_OnCommand(tonumber(step.name), 0)
      elseif reaper.set_config_var_string(step.name, step.value, 1) == 0 then
        error("REAPER не принял настройку " .. step.name, 0)
      end
      undo[#undo + 1] = back(step, before[index])
    end
  end
  reaper.UpdateArrange()
  reaper.UpdateTimeline()
  reaper.TrackList_AdjustWindows(false)
  return table.concat(undo, ";")
end

local _, script = reaper.get_action_context()
local dir = script:match("^(.*)[/\\]")
local request = read_fields(dir .. SEPARATOR .. "request.txt")
if not request or not request.id then return end

local undo = ""
local done, reason = pcall(function()
  if request.command == "open" then
    open_theme(request.theme)
  elseif request.command == "view" then
    undo = set_view(request.view or "")
  elseif request.command ~= "info" then
    error("неизвестная команда: " .. tostring(request.command), 0)
  end
end)

if done then
  write_answer(dir, request.id, {
    "status=ok",
    "version=" .. reaper.GetAppVersion(),
    "resources=" .. reaper.GetResourcePath(),
    "theme=" .. reaper.GetLastColorThemeFile(),
    "undo=" .. undo,
  })
else
  write_answer(dir, request.id, { "status=error", "message=" .. tostring(reason):gsub("[\r\n]+", " ") })
end
