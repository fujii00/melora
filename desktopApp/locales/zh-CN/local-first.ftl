
local-greeting = 你好
local-greeting-name = 你好，{ $name }
local-songs-on-device = { $count ->
    [one] { $count } 此设备上的歌曲
   *[other] { $count } 此设备上的歌曲
    }
local-add-music-folder = 添加音乐文件夹
local-shuffle-all = 随机播放所有
local-album-of-day = 每日专辑
local-artist-of-day = 今日艺术家
local-your-playlists = 您的播放列表
local-folders = 文件夹
local-explore-songs-desc = 浏览您收藏中的每首曲目
local-explore-artists-desc = 在您的音乐库中查找艺术家
local-explore-albums-desc = 浏览专辑及其曲目列表
local-explore-folders-desc = 按位置探索音乐
local-library = 本地库
local-unknown-album = 未知专辑
local-song-count = { $count ->
    [one] { $count } 歌曲
   *[other] { $count } 歌曲
    }
