
local-greeting = Hola
local-greeting-name = Hola, { $name }
local-songs-on-device = { $count ->
    [one] { $count } canción en este dispositivo
   *[other] { $count } canciones en este dispositivo
    }
local-add-music-folder = Agregar carpeta de música
local-shuffle-all = Mezclar todo
local-album-of-day = Álbum del día
local-artist-of-day = Artista del día
local-your-playlists = Tus listas de reproducción
local-folders = Carpetas
local-explore-songs-desc = Explora todas las pistas de tu colección
local-explore-artists-desc = Encuentra artistas en tu biblioteca de música
local-explore-albums-desc = Explorar álbumes y sus listas de canciones
local-explore-folders-desc = Explora la música por su ubicación
local-library = Biblioteca local
local-unknown-album = Álbum desconocido
local-song-count = { $count ->
    [one] { $count } canción
   *[other] { $count } canciones
    }
