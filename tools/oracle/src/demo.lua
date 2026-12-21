-- Демонстрационный проект: имена, цвета, папка, клипы, эффекты и состояния.

local TRACKS = {
  { "Drums", 0xe0675c, folder = 1 },
  { "Kick", 0xe0675c, armed = true, folder = 0 },
  { "Snare", 0xe0675c, muted = true, folder = -1 },
  { "Bass", 0xe0a84f, selected = true },
  { "Keys", 0x62b87a },
  { "Lead Vocal", 0x5b9be0 },
  { "Strings", 0x9a7be0 },
}
local BARS = 4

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
  if reaper.TrackFX_GetCount(track) == 0 then
    reaper.TrackFX_AddByName(track, "loser/3BandEQ", false, -1)
    reaper.TrackFX_AddByName(track, "loser/compciter", false, -1)
    if index > 1 then reaper.CreateTrackSend(track, reaper.GetTrack(0, 0)) end
    for part = 0, 1 do
      local from = part * BARS * 2 + index % 3
      local item = reaper.CreateNewMIDIItemInProj(track, from, from + BARS * 1.5, false)
      local take = reaper.GetActiveTake(item)
      local start = reaper.MIDI_GetPPQPosFromProjTime(take, from)
      for note = 0, 23 do
        local at = start + note * 480
        reaper.MIDI_InsertNote(take, false, false, at, at + 400, 0, 48 + note * index % 17, 90, true)
      end
      reaper.GetSetMediaItemTakeInfo_String(take, "P_NAME", info[1] .. " " .. part + 1, true)
      reaper.SetMediaItemSelected(item, index == 4 and part == 0)
    end
  end
end
reaper.SetMasterTrackVisibility(1)
if reaper.GetToggleCommandState(40078) == 0 then reaper.Main_OnCommand(40078, 0) end
reaper.SetEditCurPos(3, false, false)
reaper.TrackList_AdjustWindows(false)
reaper.UpdateArrange()
return reaper.TrackFX_GetCount(reaper.GetTrack(0, 0))
