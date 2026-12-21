-- Сеанс проверки: REAPER сам запускает этот файл из своей отдельной папки
-- настроек и выполняет команды, которые кладёт рядом oracle.

local SEPARATOR = package.config:sub(1, 1)
local dir = reaper.GetResourcePath() .. SEPARATOR .. "session" .. SEPARATOR

local function answer(text)
  local file = assert(io.open(dir .. "answer.part", "wb"))
  file:write(text)
  file:close()
  assert(os.rename(dir .. "answer.part", dir .. "answer.txt"))
end

-- Команда появляется переименованием готового файла. Пока оно не завершилось,
-- Windows не даёт его открыть: тогда команда читается на следующем шаге.
local function take_command()
  local path = dir .. "command.lua"
  local file = io.open(path, "rb")
  if not file then return nil end
  local code = file:read("a")
  file:close()
  os.remove(path)
  return code
end

local function step()
  local code = take_command()
  if code then
    local chunk, problem = load(code)
    if chunk then
      local done, result = pcall(chunk)
      answer((done and "ok\n" or "error\n") .. tostring(result or ""))
    else
      answer("error\n" .. problem)
    end
  end
  reaper.defer(step)
end

step()
