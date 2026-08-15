use yt_music_api::{
    LibraryPlaylist, PlaylistTrack, Recommendation, UserLibrary, PlaylistSearchResult, Playlist,
};

#[test]
fn test_playlist_track_struct() {
    let track = PlaylistTrack {
        name: "Test Song".to_string(),
        artist: "Test Artist".to_string(),
        video_id: "test_video_id".to_string(),
        duration: "3:45".to_string(),
        track_num: 1,
    };

    assert_eq!(track.name, "Test Song");
    assert_eq!(track.artist, "Test Artist");
    assert_eq!(track.video_id, "test_video_id");
    assert_eq!(track.duration, "3:45");
    assert_eq!(track.track_num, 1);
}

#[test]
fn test_playlist_track_clone() {
    let track = PlaylistTrack {
        name: "Song".to_string(),
        artist: "Artist".to_string(),
        video_id: "vid".to_string(),
        duration: "3:00".to_string(),
        track_num: 1,
    };

    let cloned = track.clone();
    assert_eq!(track.name, cloned.name);
    assert_eq!(track.artist, cloned.artist);
}

#[test]
fn test_playlist_structure() {
    let playlist = Playlist {
        name: "Test Playlist".to_string(),
        description: Some("A test playlist".to_string()),
        owner: Some("Test Owner".to_string()),
        tracks: vec![],
        thumbnails: vec![],
    };

    assert_eq!(playlist.name, "Test Playlist");
    assert!(playlist.description.is_some());
    assert!(playlist.owner.is_some());
    assert_eq!(playlist.tracks.len(), 0);
}

#[test]
fn test_playlist_optional_fields() {
    let playlist = Playlist {
        name: "No Description".to_string(),
        description: None,
        owner: None,
        tracks: vec![],
        thumbnails: vec![],
    };

    assert!(playlist.description.is_none());
    assert!(playlist.owner.is_none());
}

#[test]
fn test_playlist_with_tracks() {
    let track1 = PlaylistTrack {
        name: "Song 1".to_string(),
        artist: "Artist".to_string(),
        video_id: "vid1".to_string(),
        duration: "3:00".to_string(),
        track_num: 1,
    };

    let track2 = PlaylistTrack {
        name: "Song 2".to_string(),
        artist: "Artist".to_string(),
        video_id: "vid2".to_string(),
        duration: "4:00".to_string(),
        track_num: 2,
    };

    let playlist = Playlist {
        name: "Test".to_string(),
        description: None,
        owner: None,
        tracks: vec![track1, track2],
        thumbnails: vec![],
    };

    assert_eq!(playlist.tracks.len(), 2);
    assert_eq!(playlist.tracks[0].name, "Song 1");
    assert_eq!(playlist.tracks[1].track_num, 2);
}

#[test]
fn test_recommendation_structure() {
    let rec = Recommendation {
        name: "Recommended".to_string(),
        description: Some("Cool recommendations".to_string()),
        thumbnails: vec![],
        tracks: vec![],
    };

    assert_eq!(rec.name, "Recommended");
    assert!(rec.description.is_some());
    assert_eq!(rec.tracks.len(), 0);
}

#[test]
fn test_recommendation_with_tracks() {
    let track = PlaylistTrack {
        name: "Song".to_string(),
        artist: "Artist".to_string(),
        video_id: "vid".to_string(),
        duration: "3:00".to_string(),
        track_num: 1,
    };

    let rec = Recommendation {
        name: "Radio".to_string(),
        description: None,
        thumbnails: vec![],
        tracks: vec![track],
    };

    assert_eq!(rec.tracks.len(), 1);
    assert_eq!(rec.tracks[0].name, "Song");
}

#[test]
fn test_library_playlist_struct() {
    let lib_playlist = LibraryPlaylist {
        name: "My Playlist".to_string(),
        browse_id: "RDCLAK123".to_string(),
        thumbnails: vec![],
    };

    assert_eq!(lib_playlist.name, "My Playlist");
    assert_eq!(lib_playlist.browse_id, "RDCLAK123");
}

#[test]
fn test_user_library_empty() {
    let library = UserLibrary {
        liked_songs: vec![],
        uploads: vec![],
        playlists: vec![],
    };

    assert_eq!(library.liked_songs.len(), 0);
    assert_eq!(library.uploads.len(), 0);
    assert_eq!(library.playlists.len(), 0);
}

#[test]
fn test_user_library_with_data() {
    let track = PlaylistTrack {
        name: "Song".to_string(),
        artist: "Artist".to_string(),
        video_id: "vid".to_string(),
        duration: "3:00".to_string(),
        track_num: 1,
    };

    let playlist = LibraryPlaylist {
        name: "Playlist".to_string(),
        browse_id: "browse_id".to_string(),
        thumbnails: vec![],
    };

    let library = UserLibrary {
        liked_songs: vec![track.clone()],
        uploads: vec![track],
        playlists: vec![playlist],
    };

    assert_eq!(library.liked_songs.len(), 1);
    assert_eq!(library.uploads.len(), 1);
    assert_eq!(library.playlists.len(), 1);
}

#[test]
fn test_playlist_search_result_structure() {
    let result = PlaylistSearchResult {
        name: "Found Playlist".to_string(),
        owner: Some("Playlist Owner".to_string()),
        browse_id: "RDCLAK456".to_string(),
        thumbnails: vec![],
    };

    assert_eq!(result.name, "Found Playlist");
    assert_eq!(result.browse_id, "RDCLAK456");
    assert!(result.owner.is_some());
}

#[test]
fn test_playlist_search_result_no_owner() {
    let result = PlaylistSearchResult {
        name: "Playlist".to_string(),
        owner: None,
        browse_id: "browse_id".to_string(),
        thumbnails: vec![],
    };

    assert!(result.owner.is_none());
}

#[test]
fn test_debug_derives() {
    let track = PlaylistTrack {
        name: "Song".to_string(),
        artist: "Artist".to_string(),
        video_id: "vid".to_string(),
        duration: "3:00".to_string(),
        track_num: 1,
    };

    // Should not panic when printing
    let debug_string = format!("{:?}", track);
    assert!(debug_string.contains("PlaylistTrack"));
    assert!(debug_string.contains("Song"));
}

#[test]
fn test_all_types_clone() {
    // Verify all types implement Clone
    let track = PlaylistTrack {
        name: "Song".to_string(),
        artist: "Artist".to_string(),
        video_id: "vid".to_string(),
        duration: "3:00".to_string(),
        track_num: 1,
    };

    let _cloned_track = track.clone();

    let playlist = Playlist {
        name: "Playlist".to_string(),
        description: None,
        owner: None,
        tracks: vec![],
        thumbnails: vec![],
    };

    let _cloned_playlist = playlist.clone();

    let rec = Recommendation {
        name: "Rec".to_string(),
        description: None,
        thumbnails: vec![],
        tracks: vec![],
    };

    let _cloned_rec = rec.clone();
}
