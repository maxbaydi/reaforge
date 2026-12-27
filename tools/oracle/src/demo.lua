-- Демонстрационный проект: имена, цвета, папка, клипы со звуком и нотами,
-- огибающая с точками, эффекты и состояния.

-- Сверху то, что должно попасть на снимок: выделенный трек с огибающей. Цвета
-- чистые и яркие, какими треки красят в жизни; последний — кислотный: тема должна
-- читаться и с ним.
local TRACKS = {
  { "Bass", 0xd63af0, selected = true },
  { "Keys", 0x8a3df8, audio = true },
  { "Drums", 0xe0483e, folder = 1 },
  { "Kick", 0xe0483e, armed = true, folder = 0, audio = true },
  { "Snare", 0xe0483e, muted = true, folder = -1 },
  { "Lead Vocal", 0x2f8fe8, audio = true },
  { "Strings", 0xc5ff02 },
}
-- У этих треков выделен первый клип: с нотами и со звуком.
local PICKED = 2
local BARS = 4
-- Звук для клипов: удары с затуханием, два канала.
local WAVE = reaper.GetResourcePath() .. "/drums.wav"
local RATE, SECONDS, BEAT = 22050, 6, 0.5
-- Точки огибающей громкости первого трека: время и уровень от 0 до 1.
local POINTS = { { 0, 0.7 }, { 2, 0.7 }, { 3, 0.45 }, { 5, 0.6 }, { 6.5, 0.2 }, { 8, 0.72 } }
local LANE = "LANEHEIGHT 64 0"

local function write_wave()
  local frames, noise = {}, 1
  for frame = 0, RATE * SECONDS - 1 do
    local time = frame / RATE
    local since = time % BEAT
    -- Удары разной длины: короткие и долгие чередуются.
    local hit = math.exp(-since * (5 + time // BEAT % 4 * 4))
    noise = (noise * 1103515245 + 12345) % 0x80000000
    local hiss = noise / 0x40000000 - 1
    local tone = math.sin(2 * math.pi * 60 * since * (2 - since))
    local left = (hiss * 0.45 + tone * 0.55) * hit
    local right = (hiss * 0.6 + tone * 0.4) * hit * 0.8
    frames[#frames + 1] = string.pack("<i2i2", left * 30000 // 1, right * 30000 // 1)
  end
  local data = table.concat(frames)
  local format = string.pack("<I4I2I2I4I4I2I2", 16, 1, 2, RATE, RATE * 4, 4, 16)
  local file = assert(io.open(WAVE, "wb"))
  file:write("RIFF", string.pack("<I4", 36 + #data), "WAVEfmt ", format)
  file:write("data", string.pack("<I4", #data), data)
  file:close()
end

local function audio_item(track, from, length)
  local item = reaper.AddMediaItemToTrack(track)
  local take = reaper.AddTakeToMediaItem(item)
  local source = reaper.PCM_Source_CreateFromFile(WAVE)
  reaper.SetMediaItemTake_Source(take, source)
  reaper.SetMediaItemInfo_Value(item, "D_POSITION", from)
  reaper.SetMediaItemInfo_Value(item, "D_LENGTH", length)
  -- Волна нужна на снимке сразу, а не когда REAPER досчитает её сам.
  if reaper.PCM_Source_BuildPeaks(source, 0) ~= 0 then
    while reaper.PCM_Source_BuildPeaks(source, 1) ~= 0 do end
    reaper.PCM_Source_BuildPeaks(source, 2)
  end
  return item, take
end

local function midi_item(track, from, length, step)
  local item = reaper.CreateNewMIDIItemInProj(track, from, from + length, false)
  local take = reaper.GetActiveTake(item)
  local start = reaper.MIDI_GetPPQPosFromProjTime(take, from)
  for note = 0, 23 do
    local at = start + note * 480
    reaper.MIDI_InsertNote(take, false, false, at, at + 400, 0, 48 + note * step % 17, 90, true)
  end
  return item, take
end

local function draw_envelope(track)
  local envelope = reaper.GetTrackEnvelopeByName(track, "Volume")
  local mode = reaper.GetEnvelopeScalingMode(envelope)
  for _, point in ipairs(POINTS) do
    local value = reaper.ScaleToEnvelopeMode(mode, point[2])
    reaper.InsertEnvelopePoint(envelope, point[1], value, 0, 0, false, true)
  end
  reaper.Envelope_SortPoints(envelope)
  local _, chunk = reaper.GetEnvelopeStateChunk(envelope, "", false)
  reaper.SetEnvelopeStateChunk(envelope, chunk:gsub("LANEHEIGHT %d+ %d+", LANE), false)
end

local is_new = reaper.TrackFX_GetCount(reaper.GetTrack(0, 0)) == 0
if is_new then write_wave() end
for index, info in ipairs(TRACKS) do
  local track = reaper.GetTrack(0, index - 1)
  if not track then
    reaper.InsertTrackAtIndex(index - 1, false)
    track = reaper.GetTrack(0, index - 1)
  end
  local color = info[2]
  local native = reaper.ColorToNative(color >> 16, color >> 8 & 0xff, color & 0xff) | 0x1000000
  local function set(name, value) reaper.SetMediaTrackInfo_Value(track, name, value) end
  reaper.GetSetMediaTrackInfo_String(track, "P_NAME", info[1], true)
  set("I_CUSTOMCOLOR", native)
  set("I_FOLDERDEPTH", info.folder or 0)
  set("I_SELECTED", info.selected and 1 or 0)
  set("I_RECARM", info.armed and 1 or 0)
  set("B_MUTE", info.muted and 1 or 0)
  set("D_VOL", 10 ^ (-(index * 7 % 11) / 20))
  set("D_PAN", (index * 5 % 7 - 3) / 6)
  set("I_HEIGHTOVERRIDE", HEIGHT)
  if is_new then
    reaper.TrackFX_AddByName(track, "loser/3BandEQ", false, -1)
    reaper.TrackFX_AddByName(track, "loser/compciter", false, -1)
    if index > 1 then reaper.CreateTrackSend(track, reaper.GetTrack(0, 0)) end
    if index == 1 then draw_envelope(track) end
    for part = 0, 1 do
      local from = part * BARS * 2 + index % 3
      local item, take
      if info.audio then
        item, take = audio_item(track, from, BARS * 1.5)
      else
        item, take = midi_item(track, from, BARS * 1.5, index)
      end
      reaper.GetSetMediaItemTakeInfo_String(take, "P_NAME", info[1] .. " " .. part + 1, true)
      reaper.SetMediaItemSelected(item, index <= PICKED and part == 0)
    end
  end
end
reaper.SetMasterTrackVisibility(1)
if reaper.GetToggleCommandState(40078) == 0 then reaper.Main_OnCommand(40078, 0) end
reaper.SetEditCurPos(3, false, false)
reaper.TrackList_AdjustWindows(false)
reaper.UpdateArrange()
return reaper.TrackFX_GetCount(reaper.GetTrack(0, 0))
