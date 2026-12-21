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

local _, script = reaper.get_action_context()
local dir = script:match("^(.*)[/\\]")
local request = read_fields(dir .. SEPARATOR .. "request.txt")
if not request or not request.id then return end

local done, reason = pcall(function()
  if request.command == "open" then
    open_theme(request.theme)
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
  })
else
  write_answer(dir, request.id, { "status=error", "message=" .. tostring(reason):gsub("[\r\n]+", " ") })
end
