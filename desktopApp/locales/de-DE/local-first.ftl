
local-greeting = Hallo
local-greeting-name = Hallo, { $name }
local-songs-on-device = { $count ->
    [one] { $count } Lied auf diesem Gerät
   *[other] { $count } Songs auf diesem Gerät
    }
local-add-music-folder = Musikordner hinzufügen
local-shuffle-all = Alle mischen
local-album-of-day = Album des Tages
local-artist-of-day = Künstler des Tages
local-your-playlists = Deine Playlists
local-folders = Ordner
local-explore-songs-desc = Durchsuchen Sie jeden Titel in Ihrer Sammlung
local-explore-artists-desc = Finden Sie Künstler in Ihrer Musikbibliothek
local-explore-albums-desc = Durchsuchen Sie Alben und ihre Titellisten
local-explore-folders-desc = Entdecken Sie Musik nach ihrem Standort
local-library = Lokale Bibliothek
local-unknown-album = Unbekanntes Album
local-song-count = { $count ->
    [one] { $count } Lied
   *[other] { $count } Lieder
    }
