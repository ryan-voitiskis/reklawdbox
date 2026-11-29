CREATE TABLE djmdCue (
    ID TEXT PRIMARY KEY, ContentID TEXT, InMsec INTEGER, OutMsec INTEGER, Kind INTEGER,
    Comment TEXT COLLATE NOCASE, Color INTEGER, ColorTableIndex INTEGER, ActiveLoop INTEGER,
    rb_local_deleted INTEGER DEFAULT 0
);

INSERT INTO djmdCue (ID, ContentID, InMsec, OutMsec, Kind, Comment, Color, rb_local_deleted) VALUES
    ('101','1',1000,-1,0,'CUE(Auto)',6,0),
    ('102','1',2000,4294967295,0,'CUE(Auto)',6,0),
    ('103','1',3000,5000,4,'CUE(Auto)',1,0),
    ('104','1',4000,-1,1,'CUE(Auto)',2,0),
    ('105','1',5000,-1,0,'cue(auto)',3,0),
    ('106','2',1000,NULL,0,'CUE(Auto)',6,0),
    ('107','2',2000,-1,0,'CUE(Auto)',6,1);
