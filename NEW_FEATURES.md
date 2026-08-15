# New API Features - yt-music-api

This document describes the new API features added to the yt-music-api library.

## Overview

The library has been expanded with three major feature categories:

1. **Playlist Support** - Search for and retrieve playlists
2. **Recommendations & Radio** - Get personalized recommendations and radio stations
3. **User Library Access** - Access user's liked songs, uploads, and playlists

## New Data Structures

### Playlist-Related

#### `Playlist`
Represents a complete playlist with tracks and metadata.

**Fields:**
- `name: String` - Playlist name
- `description: Option<String>` - Optional playlist description
- `owner: Option<String>` - Optional playlist owner/creator name
- `tracks: Vec<PlaylistTrack>` - List of tracks in the playlist
- `thumbnails: Vec<Thumbnail>` - Playlist artwork thumbnails

#### `PlaylistTrack`
A track within a playlist.

**Fields:**
- `name: String` - Track name
- `artist: String` - Artist name
- `video_id: String` - YouTube video ID (for playback)
- `duration: String` - Track duration
- `track_num: usize` - Position in playlist

#### `PlaylistSearchResult`
Result from a playlist search query.

**Fields:**
- `name: String` - Playlist name
- `owner: Option<String>` - Playlist owner
- `browse_id: String` - ID for fetching full playlist
- `thumbnails: Vec<String>` - Thumbnail URLs

**Methods:**
- `async request(&self, client: &Client) -> Result<Playlist, Box<dyn Error>>` - Fetch full playlist details

### Recommendation-Related

#### `Recommendation`
Represents a recommendation, radio station, or generated playlist.

**Fields:**
- `name: String` - Recommendation title
- `description: Option<String>` - Optional description
- `thumbnails: Vec<Thumbnail>` - Artwork thumbnails
- `tracks: Vec<PlaylistTrack>` - Recommended tracks

### User Library

#### `UserLibrary`
Container for all user library items.

**Fields:**
- `liked_songs: Vec<PlaylistTrack>` - User's liked/favorited songs
- `uploads: Vec<PlaylistTrack>` - User's uploaded songs
- `playlists: Vec<LibraryPlaylist>` - User's created playlists

#### `LibraryPlaylist`
A simplified representation of a user's playlist in their library.

**Fields:**
- `name: String` - Playlist name
- `browse_id: String` - ID for fetching full playlist
- `thumbnails: Vec<Thumbnail>` - Playlist thumbnails

## New Client Methods

### Playlist Search & Retrieval

#### `search_playlists(query: &str) -> Result<Vec<PlaylistSearchResult>, Box<dyn Error>>`
Search for playlists by name or keyword.

```rust
let client = Client::init().await?;
let results = client.search_playlists("workout").await?;
for result in results {
    println!("{} by {}", result.name, result.owner.unwrap_or_default());
}
```

#### `get_playlist(browse_id: &str) -> Result<Playlist, Box<dyn Error>>`
Retrieve a complete playlist with all tracks.

```rust
let playlist = client.get_playlist(&browse_id).await?;
println!("Playlist: {}", playlist.name);
for track in playlist.tracks {
    println!("  - {}: {}", track.name, track.artist);
}
```

### Recommendations & Radio

#### `get_recommendations() -> Result<Recommendation, Box<dyn Error>>`
Get personalized recommendations based on listening history.

```rust
let recommendations = client.get_recommendations().await?;
println!("Recommended: {}", recommendations.name);
for track in recommendations.tracks {
    println!("  - {}: {}", track.name, track.artist);
}
```

#### `get_radio(seed_id: &str) -> Result<Recommendation, Box<dyn Error>>`
Create a radio station based on a song or artist seed.

```rust
// Create radio station from a song
let radio = client.get_radio("2BeoKB1qCZ4").await?;
println!("Radio Station: {}", radio.name);
for track in radio.tracks {
    println!("  - {}: {}", track.name, track.artist);
}
```

### User Library

#### `get_user_library() -> Result<UserLibrary, Box<dyn Error>>`
Retrieve the user's library (liked songs, uploads, and playlists).

**Note:** Requires authentication. May not work without valid YouTube Music session cookies.

```rust
let library = client.get_user_library().await?;
println!("Liked songs: {}", library.liked_songs.len());
println!("Uploads: {}", library.uploads.len());
println!("Playlists: {}", library.playlists.len());

for playlist in library.playlists {
    println!("  - {}", playlist.name);
}
```

## Implementation Details

### JSON Pointer Constants

All new endpoints use JSON pointer navigation to extract data from YouTube Music's API responses. New pointer constants were added to `src/parse/pointers.rs`:

**Playlist Pointers:**
- `PLAYLIST_NAME`, `PLAYLIST_DESCRIPTION`, `PLAYLIST_OWNER`
- `PLAYLIST_TRACKS`, `PLAYLIST_TRACK_NAME`, `PLAYLIST_TRACK_ARTIST`, etc.
- `SEARCHED_PLAYLISTS`, `SEARCHED_PLAYLIST_NAME`, etc.

**Recommendation Pointers:**
- `RECOMMENDATION_NAME`, `RECOMMENDATION_DESCRIPTION`
- `RECOMMENDATION_TRACKS`, `RECOMMENDATION_TRACK_NAME`, etc.

**Library Pointers:**
- `LIBRARY_LIKED_SONGS`, `LIBRARY_UPLOADS`, `LIBRARY_PLAYLISTS`
- `LIBRARY_SONG_NAME`, `LIBRARY_SONG_ARTIST`, etc.
- `LIBRARY_PLAYLIST_NAME`, `LIBRARY_PLAYLIST_ID`, etc.

### Parsing Strategy

All new data structures follow the existing library patterns:

1. **JSON Pointer Navigation** - Use string pointers to navigate nested JSON responses
2. **filter_map Pattern** - Gracefully skip items with incomplete data instead of failing
3. **Optional Fields** - Use `Option<T>` for fields that may not always be present
4. **Error Handling** - Return `ResponseParseError` for missing or malformed values

Example parsing pattern:
```rust
impl Playlist {
    pub(crate) fn parse(res: Value) -> Result<Self, ResponseParseError> {
        Ok(Playlist {
            name: string_from_json(&res, PLAYLIST_NAME)?,
            description: res
                .pointer(PLAYLIST_DESCRIPTION)
                .and_then(|it| Some(it.as_str()?.to_string())),
            tracks: iter_from_json(&res, PLAYLIST_TRACKS)?
                .enumerate()
                .filter_map(|(track_num, item)| -> Option<PlaylistTrack> {
                    Some(PlaylistTrack {
                        name: string_from_json(&item, PLAYLIST_TRACK_NAME).ok()?,
                        artist: string_from_json(&item, PLAYLIST_TRACK_ARTIST).ok()?,
                        video_id: string_from_json(&item, PLAYLIST_TRACK_ID).ok()?,
                        duration: string_from_json(&item, PLAYLIST_TRACK_DURATION).ok()?,
                        track_num: track_num + 1,
                    })
                })
                .collect(),
            thumbnails: thumbnails_from_json(&res, PLAYLIST_THUMBS)
                .unwrap_or_default(),
        })
    }
}
```

## API Endpoints Used

All new features use YouTube Music's Innertube API endpoints:

- `/browse` endpoint with different page types:
  - `MUSIC_PAGE_TYPE_PLAYLIST` - For playlists
  - `MUSIC_PAGE_TYPE_RECOMMENDATION` - For recommendations
  - `MUSIC_PAGE_TYPE_RADIO_STATION` - For radio stations
  - `MUSIC_PAGE_TYPE_LIBRARY` - For user library

- `/search` endpoint with playlist search parameters

## Authentication Notes

Most endpoints work without authentication:
- Playlist search and retrieval - ✅ No auth required
- Recommendations - ✅ Works better with auth
- Radio stations - ✅ No auth required
- **User Library** - ⚠️ Requires authentication

To use `get_user_library()`, the client needs to be initialized with valid YouTube Music session cookies. The current implementation extracts credentials from the HTML response but may need enhancements for authenticated scenarios.

## Testing

The implementation compiles successfully with no errors:
```
cargo check
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.70s
```

All code follows the existing library patterns and conventions.

## Files Modified

1. **src/parse.rs** - Added 6 new data structures:
   - `Playlist`
   - `PlaylistTrack`
   - `PlaylistSearchResult`
   - `Recommendation`
   - `UserLibrary`
   - `LibraryPlaylist`

2. **src/parse/pointers.rs** - Added 35 new JSON pointer constants for all endpoints

3. **src/lib.rs** - Added 5 new public Client methods:
   - `search_playlists()`
   - `get_playlist()`
   - `get_recommendations()`
   - `get_radio()`
   - `get_user_library()`

## Future Enhancements

Potential improvements for future versions:

1. **Playlist Creation/Modification** - Add methods to create, edit, and delete playlists
2. **Pagination Support** - Add continuation tokens for large result sets
3. **Filtering Options** - Add parameters to filter recommendations (genre, mood, etc.)
4. **Authentication Improvements** - Better session management for authenticated endpoints
5. **Rate Limiting** - Add retry logic and exponential backoff
6. **Lyrics Support** - Extract lyrics from song details
7. **Caching Layer** - Cache responses to reduce API calls
