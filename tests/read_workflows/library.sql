-- Synthetic library for the black-box CLI / MCP parity checks. @MUSIC@ is
-- replaced with the SQL-escaped path of a newly created test directory.
CREATE TABLE djmdContent (
    ID TEXT PRIMARY KEY, UUID TEXT, Title TEXT, ArtistID TEXT, AlbumID TEXT,
    GenreID TEXT, KeyID TEXT, LabelID TEXT, ColorID TEXT, RemixerID TEXT,
    BPM INTEGER, Rating INTEGER, Commnt TEXT, ReleaseYear INTEGER, Length INTEGER,
    FolderPath TEXT, DJPlayCount INTEGER, BitRate INTEGER, SampleRate INTEGER,
    FileType INTEGER, created_at TEXT, rb_local_deleted INTEGER DEFAULT 0
);
CREATE TABLE djmdArtist (ID TEXT PRIMARY KEY, Name TEXT);
CREATE TABLE djmdAlbum (ID TEXT PRIMARY KEY, Name TEXT);
CREATE TABLE djmdGenre (ID TEXT PRIMARY KEY, Name TEXT);
CREATE TABLE djmdKey (ID TEXT PRIMARY KEY, ScaleName TEXT);
CREATE TABLE djmdLabel (ID TEXT PRIMARY KEY, Name TEXT);
CREATE TABLE djmdColor (ID TEXT PRIMARY KEY, ColorCode INTEGER, Commnt TEXT);
CREATE TABLE djmdPlaylist (ID TEXT PRIMARY KEY, Attribute INTEGER, rb_local_deleted INTEGER);
CREATE TABLE djmdSongPlaylist (ContentID TEXT, PlaylistID TEXT);
INSERT INTO djmdArtist VALUES ('A', 'Fixture Artist');
INSERT INTO djmdContent (ID, UUID, Title, ArtistID, FolderPath) VALUES
    ('1','u1','Shared title','A','@MUSIC@/crate_100%/Original.wav'),
    ('2','u2','Shared title','A','@MUSIC@/crate_100%/Copy.wav'),
    ('3','u3','Broken track','A','@MUSIC@/crate_100%/Missing.wav'),
    ('4','u4','Other track','A','@MUSIC@/crate_100%-archive/Other.wav'),
    ('5','u5','Other track','A','@MUSIC@/crate_100%-archive/Other copy.wav');
INSERT INTO djmdPlaylist VALUES ('p1', 0, 0);
INSERT INTO djmdSongPlaylist VALUES ('1', 'p1');
INSERT INTO djmdContent (ID, UUID, Title, FolderPath) VALUES
    ('9','u9','Factory sampler','@MUSIC@/rekordbox/Sampler/Factory.wav');
