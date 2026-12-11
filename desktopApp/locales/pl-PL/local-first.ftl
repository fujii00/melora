
local-greeting = Witam,
local-greeting-name = Witam, { $name }
local-songs-on-device = { $count ->
    [one] { $count } utwór na tym urządzeniu
    [few] { $count } utwory na tym urządzeniu
    [many] { $count } utworów na tym urządzeniu
   *[other] { $count } utwory na tym urządzeniu
    }
local-add-music-folder = Dodaj folder muzyczny
local-shuffle-all = Potasuj wszystkie
local-album-of-day = Album dnia
local-artist-of-day = Artysta dnia
local-your-playlists = Twoje listy odtwarzania
local-folders = Foldery
local-explore-songs-desc = Przeglądaj każdy utwór w swojej kolekcji
local-explore-artists-desc = Znajdź artystów w swojej bibliotece muzycznej
local-explore-albums-desc = Przeglądaj albumy i ich listy utworów
local-explore-folders-desc = Odkrywaj muzykę według jej lokalizacji
local-library = Biblioteka lokalna
local-unknown-album = Nieznany album
local-song-count = { $count ->
    [one] { $count } utwór
    [few] { $count } utwory
    [many] { $count } utworów
   *[other] { $count } utwory
    }
