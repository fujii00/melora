
local-greeting = Halo
local-greeting-name = Halo, { $name }
local-songs-on-device = { $count ->
    [one] { $count } di perangkat ini
   *[other] { $count } lagu di perangkat ini
    }
local-add-music-folder = Tambahkan folder musik
local-shuffle-all = Kocok semua
local-album-of-day = Album Hari Ini
local-artist-of-day = Artis Hari Ini
local-your-playlists = Daftar putar Anda
local-folders = Folder
local-explore-songs-desc = Jelajahi setiap lagu dalam koleksi Anda
local-explore-artists-desc = Temukan artis di perpustakaan musik Anda
local-explore-albums-desc = Jelajahi album dan daftar lagunya
local-explore-folders-desc = Jelajahi musik berdasarkan lokasinya
local-library = Perpustakaan lokal
local-unknown-album = Album tidak diketahui
local-song-count = { $count ->
    [one] { $count } lagu
   *[other] { $count } lagu
    }
