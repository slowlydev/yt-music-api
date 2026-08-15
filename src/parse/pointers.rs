pub const ARTIST_NAME: &str = "/header/musicImmersiveHeaderRenderer/title/runs/0/text";
pub const ARTIST_DESCIPTION: &str = "/header/musicImmersiveHeaderRenderer/description/runs/0/text";
pub const ARTIST_ALBUMS: &str = "/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/1/musicCarouselShelfRenderer/contents";
pub const ARTIST_SINGLES: &str = "/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/2/musicCarouselShelfRenderer/contents";
pub const ARTIST_PRODUCT_NAME: &str = "/musicTwoRowItemRenderer/title/runs/0/text";
pub const ARTIST_PRODUCT_ID: &str =
    "/musicTwoRowItemRenderer/title/runs/0/navigationEndpoint/browseEndpoint/browseId";
pub const ARTIST_PRODUCT_THUMBS: &str =
    "/musicTwoRowItemRenderer/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails";
pub const ARTIST_ALBUM_YEAR: &str = "/musicTwoRowItemRenderer/subtitle/runs/2/text";
pub const ARTIST_SINGLE_YEAR: &str = "/musicTwoRowItemRenderer/subtitle/runs/0/text";

pub const ALBUM_NAME: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/title/runs/0/text";
pub const ALBUM_YEAR: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/subtitle/runs/0/text";
pub const ALBUM_THUMBS: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails";
pub const ALBUM_TRACKS: &str = "/contents/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents/0/musicShelfRenderer/contents/0/musicResponsiveListItemRenderer/flexColumns";
pub const ALBUM_TRACK_NAME: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const ALBUM_TRACK_ID: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/navigationEndpoint/watchEndpoint/videoId";

pub const THUMBNAIL_URL: &str = "/url";
pub const THUMBNAIL_HEIGHT: &str = "/height";
pub const THUMBNAIL_WIDTH: &str = "/width";

pub const SEARCHED_ARTISTS: &str = "/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicShelfRenderer/contents";
pub const SEARCHED_ARTIST_NAME: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const SEARCHED_ARTIST_SUBS: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/2/text";
pub const SEARCHED_ARTIST_ID: &str =
    "/musicResponsiveListItemRenderer/navigationEndpoint/browseEndpoint/browseId";

pub const SEARCHED_SONGS: &str = "/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicShelfRenderer/contents";
pub const SEARCHED_SONG_TITLE: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const SEARCHED_SONG_ARTIST: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const SEARCHED_SONG_ALBUM: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/2/text";
pub const SEARCHED_SONG_DURATION: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/4/text";
pub const SEARCHED_SONG_ID: &str = "/musicResponsiveListItemRenderer/playlistItemData/videoId";
pub const SEARCHED_SONG_THUMBNAILS: &str =
    "/musicResponsiveListItemRenderer/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails";

pub const SONG_TITLE: &str = "/videoDetails/title";
pub const SONG_ARTIST: &str = "/videoDetails/author";
// album not possbile for now
pub const SONG_DURATION: &str = "/videoDetails/lengthSeconds";
pub const SONG_THUMBNAILS: &str = "/videoDetails/thumbnail/thumbnails";
pub const SONG_ID: &str = "/videoDetails/videoId";

// Playlist pointers
pub const PLAYLIST_NAME: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/title/runs/0/text";
pub const PLAYLIST_DESCRIPTION: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/description/runs/0/text";
pub const PLAYLIST_OWNER: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/subtitle/runs/2/text";
pub const PLAYLIST_THUMBS: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails";
pub const PLAYLIST_TRACKS: &str = "/contents/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents/0/musicShelfRenderer/contents";
pub const PLAYLIST_TRACK_NAME: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const PLAYLIST_TRACK_ARTIST: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const PLAYLIST_TRACK_DURATION: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/2/text";
pub const PLAYLIST_TRACK_ID: &str = "/musicResponsiveListItemRenderer/playlistItemData/videoId";

// Playlist search pointers
pub const SEARCHED_PLAYLISTS: &str = "/contents/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicShelfRenderer/contents";
pub const SEARCHED_PLAYLIST_NAME: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const SEARCHED_PLAYLIST_OWNER: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const SEARCHED_PLAYLIST_ID: &str = "/musicResponsiveListItemRenderer/navigationEndpoint/browseEndpoint/browseId";
pub const SEARCHED_PLAYLIST_THUMBNAILS: &str = "/musicResponsiveListItemRenderer/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails";

// Recommendation pointers (for generated playlists and radio stations)
pub const RECOMMENDATION_NAME: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/title/runs/0/text";
pub const RECOMMENDATION_DESCRIPTION: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/description/runs/0/text";
pub const RECOMMENDATION_THUMBS: &str = "/contents/twoColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicResponsiveHeaderRenderer/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails";
pub const RECOMMENDATION_TRACKS: &str = "/contents/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents/0/musicShelfRenderer/contents";
pub const RECOMMENDATION_TRACK_NAME: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const RECOMMENDATION_TRACK_ARTIST: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const RECOMMENDATION_TRACK_DURATION: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/2/text";
pub const RECOMMENDATION_TRACK_ID: &str = "/musicResponsiveListItemRenderer/playlistItemData/videoId";

// User Library pointers
pub const LIBRARY_LIKED_SONGS: &str = "/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/0/musicShelfRenderer/contents";
pub const LIBRARY_UPLOADS: &str = "/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/1/musicShelfRenderer/contents";
pub const LIBRARY_PLAYLISTS: &str = "/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents/2/musicCarouselShelfRenderer/contents";
pub const LIBRARY_SONG_NAME: &str = "/musicResponsiveListItemRenderer/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const LIBRARY_SONG_ARTIST: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text";
pub const LIBRARY_SONG_DURATION: &str = "/musicResponsiveListItemRenderer/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs/2/text";
pub const LIBRARY_SONG_ID: &str = "/musicResponsiveListItemRenderer/playlistItemData/videoId";
pub const LIBRARY_PLAYLIST_NAME: &str = "/musicTwoRowItemRenderer/title/runs/0/text";
pub const LIBRARY_PLAYLIST_ID: &str = "/musicTwoRowItemRenderer/title/runs/0/navigationEndpoint/browseEndpoint/browseId";
pub const LIBRARY_PLAYLIST_THUMBS: &str = "/musicTwoRowItemRenderer/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails";
