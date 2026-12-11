
local-greeting = Привіт,
local-greeting-name = Привіт, { $name }
local-songs-on-device = { $count ->
    [one] { $count } пісня на этом устройстве
    [few] { $count } пісні на этом устройстве
    [many] { $count } пісень на этом устройстве
   *[other] { $count } пісні на этом устройстве
    }
local-add-music-folder = Додати музичну папку
local-shuffle-all = Перемішайте всі
local-album-of-day = Альбом дня
local-artist-of-day = Художник дня
local-your-playlists = Ваші списки відтворення
local-folders = Папки
local-explore-songs-desc = Переглядайте кожен трек у своїй колекції
local-explore-artists-desc = Знайдіть виконавців у своїй музичній бібліотеці
local-explore-albums-desc = Переглядайте альбоми та їхні списки треків
local-explore-folders-desc = Досліджуйте музику за її розташуванням
local-library = Локальна бібліотека
local-unknown-album = Невідомий альбом
local-song-count = { $count ->
    [one] { $count } пісня
    [few] { $count } пісні
    [many] { $count } пісень
   *[other] { $count } пісні
    }
