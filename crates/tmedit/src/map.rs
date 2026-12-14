// ABOUTME: A map file opened for editing: its block chunk (0x0304301F) parsed field by field as stored, and written back
// ABOUTME: into the body continuing the body's lookback string table, with the UID and name kept in step in the headers.

use gbx::class_ids::wrap_chunk_id;
use gbx::{format_err, ChunkSpan, GbxFile, IdState, RawId, Reader, Result, Writer};
use tmreplay::{read_block_skin, read_waypoint_property, reader_at_block_chunk};

use crate::tail::{drop_clips, read_tail, Tail};

const COMMON_HEADER: u32 = 0x0304_3003;
const XML_HEADER: u32 = 0x0304_3005;
const DESCRIPTION_HEADER: u32 = 0x0304_3002;
/// Map parameter chunks holding medal times, and the body's checkpoint list
const MEDALS: u32 = 0x0305_B004;
const MEDALS_WITH_TIP: u32 = 0x0305_B00A;
const CHECKPOINT_LIST: u32 = 0x0304_3017;
const FACADE: u32 = 0xFACA_DE01;
const SKIP: u32 = 0x534B_4950; // "PIKS"
/// Flags bit 15: the block has an author and a skin node (custom sign textures)
const HAS_SKIN: u32 = 1 << 15;
/// Flags bit 12: the block stands on the ground and uses its ground variant
const GROUND: u32 = 1 << 12;
/// Flags bit 13: a clip marker, where the game connects neighbouring blocks
const CLIP: u32 = 1 << 13;

/// A block's custom skin: the author ID and the skin node's bytes, kept as read
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skin {
    pub author: RawId,
    pub node: Vec<u8>,
}

/// One block as the chunk stores it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub name: String,
    pub dir: u8,
    /// Grid coordinates as stored; from chunk version 6, X and Z are one higher than the block's cell
    pub stored: [u8; 3],
    pub flags: u32,
    pub skin: Option<Skin>,
    /// TM2 (ManiaPlanet) data some blocks carry after the skin
    pub extras: Extras,
}

/// What TM2 adds to a block when its flags ask for it: checkpoint order (bit 20), card event IDs (bit 18), and a
/// decal (bit 17). IDs are kept as IDs so they go through the string table when written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extras {
    /// The waypoint property node's bytes, kept as read
    pub waypoint: Option<Vec<u8>>,
    /// Two ints and a list of idents for each card
    pub cards: Vec<(i32, i32, Vec<[RawId; 3]>)>,
    /// The decal's ID, intensity, and variant
    pub decal: Option<(RawId, i32, i32)>,
}

const WAYPOINT: u32 = 1 << 20;
const CARDS: u32 = 1 << 18;
const DECAL: u32 = 1 << 17;
/// Flags bit 19: a character physics property (Shootmania), which this editor doesn't read
const CHAR_PHYSICS: u32 = 1 << 19;

impl Block {
    pub fn is_ground(&self) -> bool {
        self.flags & GROUND != 0
    }

    pub fn is_clip(&self) -> bool {
        self.flags & CLIP != 0
    }
}

/// The block chunk's fields in the order they are stored
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockChunk {
    /// UID, collection, author
    pub map_info: [RawId; 3],
    pub map_name: String,
    pub decoration: [RawId; 3],
    pub size: [i32; 3],
    pub need_unlock: u32,
    pub version: i32,
    pub blocks: Vec<Block>,
}

impl BlockChunk {
    fn shift(&self) -> i32 {
        if self.version >= 6 {
            1
        } else {
            0
        }
    }

    /// A block's grid cell
    pub fn cell(&self, index: usize) -> [i32; 3] {
        let s = self.blocks[index].stored;
        [s[0] as i32 - self.shift(), s[1] as i32, s[2] as i32 - self.shift()]
    }

    /// Moves a block to a grid cell inside the map
    pub fn set_cell(&mut self, index: usize, cell: [i32; 3]) -> Result<()> {
        if (0..3).any(|i| cell[i] < 0 || cell[i] >= self.size[i]) {
            return format_err(format!("cell {cell:?} is outside the map ({:?})", self.size));
        }
        let shift = self.shift();
        self.blocks[index].stored = [(cell[0] + shift) as u8, cell[1] as u8, (cell[2] + shift) as u8];
        Ok(())
    }

    /// Adds a block (base variant, no skin) at a grid cell and returns its index
    pub fn add(&mut self, name: &str, cell: [i32; 3], dir: u8, is_ground: bool) -> Result<usize> {
        self.blocks.push(Block { name: name.to_owned(), dir: dir % 4, stored: [0; 3], flags: if is_ground { GROUND } else { 0 }, skin: None, extras: Extras::default() });
        let index = self.blocks.len() - 1;
        if let Err(e) = self.set_cell(index, cell) {
            self.blocks.pop();
            return Err(e);
        }
        Ok(index)
    }

    /// Turns a block a quarter turn clockwise
    pub fn rotate(&mut self, index: usize) {
        let b = &mut self.blocks[index];
        b.dir = (b.dir + 1) % 4;
    }

    /// Marks a block as standing on the ground or not; its variant is reset to the base one
    pub fn set_ground(&mut self, index: usize, is_ground: bool) {
        let b = &mut self.blocks[index];
        b.flags = (b.flags & !(GROUND | 0xFFF)) | if is_ground { GROUND } else { 0 };
    }

    fn write(&self, w: &mut Writer) {
        self.map_info.iter().for_each(|id| w.id_raw(id));
        w.string(&self.map_name);
        self.decoration.iter().for_each(|id| w.id_raw(id));
        w.int3(self.size);
        w.u32(self.need_unlock);
        w.i32(self.version);
        w.i32(self.blocks.len() as i32);
        for b in &self.blocks {
            w.id_text(&b.name);
            w.u8(b.dir);
            w.raw(&b.stored);
            if self.version == 0 {
                w.u16(b.flags as u16);
            } else {
                w.u32(b.flags);
            }
            if let Some(skin) = &b.skin {
                w.id_raw(&skin.author);
                w.raw(&skin.node);
            }
            if self.version >= 2 {
                write_extras(w, b);
            }
        }
    }
}

fn read_block_chunk(r: &mut Reader, body: &[u8]) -> Result<BlockChunk> {
    let map_info = [r.id_raw()?, r.id_raw()?, r.id_raw()?];
    let map_name = r.string()?;
    let decoration = [r.id_raw()?, r.id_raw()?, r.id_raw()?];
    let size = r.int3()?;
    let need_unlock = r.u32()?;
    let version = r.i32()?;
    let count = r.count()?;
    // Each block takes at least 10 bytes
    let mut blocks = Vec::with_capacity(count.min(r.remaining() / 10));
    for _ in 0..count {
        let name = match r.id_raw()?.text {
            Some(name) => name,
            None => return format_err("a block name isn't a string"),
        };
        let dir = r.u8()?;
        let stored = [r.u8()?, r.u8()?, r.u8()?];
        let flags = if version == 0 { r.u16()? as u32 } else { r.u32()? };
        let skin = if flags & HAS_SKIN != 0 {
            let author = r.id_raw()?;
            let start = r.pos;
            r.node_ref(read_block_skin)?;
            Some(Skin { author, node: body[start..r.pos].to_vec() })
        } else {
            None
        };
        let extras = if version >= 2 { read_extras(r, body, flags)? } else { Extras::default() };
        blocks.push(Block { name, dir, stored, flags, skin, extras });
    }
    Ok(BlockChunk { map_info, map_name, decoration, size, need_unlock, version, blocks })
}

/// The TM2 extras the flags ask for, in GBX.NET's order
fn read_extras(r: &mut Reader, body: &[u8], flags: u32) -> Result<Extras> {
    if flags & CHAR_PHYSICS != 0 {
        return format_err(format!("block flags 0x{flags:x} need data this editor doesn't handle"));
    }
    let mut extras = Extras::default();
    if flags & WAYPOINT != 0 {
        let start = r.pos;
        r.node_ref(read_waypoint_property)?;
        extras.waypoint = Some(body[start..r.pos].to_vec());
    }
    if flags & CARDS != 0 {
        for _ in 0..r.count()? {
            let (a, b) = (r.i32()?, r.i32()?);
            let idents = (0..r.count()?).map(|_| Ok([r.id_raw()?, r.id_raw()?, r.id_raw()?])).collect::<Result<_>>()?;
            extras.cards.push((a, b, idents));
        }
    }
    if flags & DECAL != 0 {
        extras.decal = Some((r.id_raw()?, r.i32()?, r.i32()?));
    }
    Ok(extras)
}

fn write_extras(w: &mut Writer, b: &Block) {
    if b.flags & WAYPOINT != 0 {
        w.raw(b.extras.waypoint.as_deref().unwrap_or(&(-1i32).to_le_bytes()));
    }
    if b.flags & CARDS != 0 {
        w.i32(b.extras.cards.len() as i32);
        for (a, c, idents) in &b.extras.cards {
            w.i32(*a);
            w.i32(*c);
            w.i32(idents.len() as i32);
            idents.iter().flatten().for_each(|id| w.id_raw(id));
        }
    }
    if b.flags & DECAL != 0 {
        let (id, intensity, variant) = b.extras.decal.clone().unwrap_or((RawId { index: u32::MAX, text: None }, 1, -1));
        w.id_raw(&id);
        w.i32(intensity);
        w.i32(variant);
    }
}

/// A map file with its block chunk parsed out of the body
#[derive(Debug, Clone)]
pub struct Map {
    pub file: GbxFile,
    pub chunk: BlockChunk,
    /// Where the block chunk's ID starts in the body and where its data ends
    start: usize,
    end: usize,
    /// The lookback string table at the chunk's start and end, as the original file has it
    ids_before: IdState,
    ids_after: IdState,
    /// What follows the block chunk
    pub tail: Tail,
}

impl Map {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let file = GbxFile::parse(bytes)?;
        let (chunk, start, end, ids_before, ids_after) = {
            let (mut r, start) = reader_at_block_chunk(&file)?;
            let ids_before = r.id_state();
            let chunk = read_block_chunk(&mut r, &file.body)?;
            // A misread chunk would leave the reader somewhere other than the next chunk's ID: the end marker, a map
            // chunk, or a skippable chunk (extensions use other class IDs)
            let word = |at: usize| file.body.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
            match (word(r.pos), word(r.pos + 4)) {
                (Some(next), _) if next == FACADE || wrap_chunk_id(next) & 0xFFFF_F000 == 0x0304_3000 => {}
                (_, Some(SKIP)) => {}
                _ => return format_err("the block chunk didn't end where the next chunk starts"),
            }
            (chunk, start, r.pos, ids_before, r.id_state())
        };
        let tail = read_tail(&file.body, end, ids_after.strings.len());
        Ok(Self { file, chunk, start, end, ids_before, ids_after, tail })
    }

    pub fn uid(&self) -> &str {
        self.chunk.map_info[0].text.as_deref().unwrap_or("")
    }

    pub fn author(&self) -> &str {
        self.chunk.map_info[2].text.as_deref().unwrap_or("")
    }

    /// The block chunk's data, encoded after the chunks before it. Later chunks may refer to strings by their slot in
    /// the table, so an edit that changes the table is refused unless nothing after the chunk can do that.
    pub fn encode_chunk(&self) -> Result<Vec<u8>> {
        let mut w = Writer::with_id_state(&self.ids_before);
        self.chunk.write(&mut w);
        if w.id_state() != self.ids_after && !self.tail.ids_free() {
            return format_err(if self.tail.clip_spans.is_empty() {
                "this map has chunks after its blocks that TMTools can't read, so block types can't be added or used up"
            } else {
                "this map's MediaTracker clips may refer to block names; drop the clips to add or use up block types"
            });
        }
        Ok(w.bytes)
    }

    /// Removes the MediaTracker clips (intro, in-game, end-race, and global), which frees the block chunk to change
    /// the string table
    pub fn drop_clips(&mut self) {
        self.file.body = drop_clips(&self.file.body, &self.tail);
        self.tail = read_tail(&self.file.body, self.end, self.ids_after.strings.len());
    }

    /// The body with the block chunk re-encoded and everything else as read
    pub fn body(&self) -> Result<Vec<u8>> {
        let body = &self.file.body;
        let mut out = Vec::with_capacity(body.len());
        out.extend_from_slice(&body[..self.start + 4]);
        out.extend(self.encode_chunk()?);
        out.extend_from_slice(&body[self.end..]);
        Ok(out)
    }

    /// The whole file; `compress` wraps the body as stored LZO the way the game expects, else it is left uncompressed
    pub fn to_bytes(&self, compress: bool) -> Result<Vec<u8>> {
        Ok(self.file.write(&self.body()?, compress))
    }

    /// Gives the map a new UID and name in the block chunk, the common header, and the XML header, so the game sees
    /// it as a separate map
    pub fn set_identity(&mut self, uid: &str, name: &str) -> Result<()> {
        let old_uid = self.uid().to_owned();
        // The UID string's slot in the table now holds the new UID
        for (_, s) in self.ids_after.strings.iter_mut().filter(|(_, s)| *s == old_uid) {
            *s = uid.to_owned();
        }
        self.chunk.map_info[0] = RawId { index: string_flag(&self.chunk.map_info[0]), text: Some(uid.to_owned()) };
        self.chunk.map_name = name.to_owned();

        for header in &mut self.file.header_chunks {
            match header.id {
                COMMON_HEADER => header.data = rewrite_common_header(&header.data, Some(uid), Some(name), None)?,
                XML_HEADER => header.data = rewrite_xml_header(&header.data, &[("uid", uid), ("name", name)])?,
                _ => {}
            }
        }
        Ok(())
    }

    /// Clears the map's validation, for a map whose blocks changed: the medal and author times in the headers and the
    /// body become unset, and the checkpoint list (skippable chunk 0x03043017) is dropped for the game to rebuild
    pub fn clear_validation(&mut self) -> Result<()> {
        let trace = tmreplay::trace_body(&self.file);
        let mut body = self.file.body.clone();
        for span in trace.spans.iter().filter(|s| s.data_start < self.start) {
            clear_medal_times(&mut body, span)?;
        }
        if let Some(span) = trace.spans.iter().find(|s| s.id == CHECKPOINT_LIST && s.depth == 0 && s.end <= self.start) {
            body.drain(span.start..span.end);
            let removed = span.end - span.start;
            self.start -= removed;
            self.end -= removed;
        }
        self.file.body = body;
        self.tail = read_tail(&self.file.body, self.end, self.ids_after.strings.len());

        for header in &mut self.file.header_chunks {
            match header.id {
                DESCRIPTION_HEADER => clear_description_times(&mut header.data)?,
                XML_HEADER => {
                    header.data = rewrite_xml_element(&header.data, "times", &[("bronze", "-1"), ("silver", "-1"), ("gold", "-1"), ("authortime", "-1"), ("authorscore", "0")])?
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Makes `login` the map's author, so the game lets that player open it in the editor without paying coppers
    pub fn set_author(&mut self, login: &str) -> Result<()> {
        let old = self.author().to_owned();
        // The author's slot in the table now holds the new login; other strings never match a login
        if let Some((_, s)) = self.ids_after.strings.iter_mut().find(|(_, s)| *s == old) {
            *s = login.to_owned();
        }
        self.chunk.map_info[2] = RawId { index: string_flag(&self.chunk.map_info[2]), text: Some(login.to_owned()) };
        for header in &mut self.file.header_chunks {
            match header.id {
                COMMON_HEADER => header.data = rewrite_common_header(&header.data, None, None, Some(login))?,
                XML_HEADER => header.data = rewrite_xml_header(&header.data, &[("author", login)])?,
                _ => {}
            }
        }
        Ok(())
    }
}

/// The flag a string replacing this ID is stored with: the ID's own when it was a string, else the usual one
fn string_flag(id: &RawId) -> u32 {
    match id.index & 0xC000_0000 {
        flag @ (0x4000_0000 | 0x8000_0000) if id.text.is_some() => flag,
        _ => 0x4000_0000,
    }
}

/// Unsets the four medal times in a chunk of challenge parameters, staying inside the chunk; other chunks are left as
/// they are
fn clear_medal_times(body: &mut [u8], span: &ChunkSpan) -> Result<()> {
    let times = match span.id {
        // Bronze, silver, gold, and author times, then a count
        MEDALS => span.data_start,
        // A tip, then the same four times
        MEDALS_WITH_TIP => {
            let mut r = Reader::new(&body[span.data_start..span.end]);
            r.string()?;
            span.data_start + r.pos
        }
        _ => return Ok(()),
    };
    // The trace keeps a chunk's end inside the body
    if times + 16 > span.end {
        return format_err(format!("medal chunk 0x{:08X} is too short for its times", span.id));
    }
    body[times..times + 16].fill(0xFF);
    Ok(())
}

/// Header 0x03043002: a version byte, (before version 2) the map ident and name, the need-unlock flag, the four medal
/// times, then by version a byte, the cost, the lap flag, the mode, the clones flag, and the author score
fn clear_description_times(data: &mut [u8]) -> Result<()> {
    let mut r = Reader::new(data);
    let version = r.u8()?;
    if version < 2 {
        r.ident()?;
        r.string()?;
    }
    r.u32()?; // need unlock
    if version < 1 {
        return Ok(());
    }
    let times = r.pos;
    let mut score = times + 16 + if version == 2 { 1 } else { 0 };
    for (from, size) in [(4, 4), (5, 4), (6, 4), (9, 4)] {
        if version >= from {
            score += size;
        }
    }
    let Some(medals) = data.get_mut(times..times + 16) else { return format_err("description header is too short for its medal times") };
    medals.fill(0xFF);
    if version >= 10 && score + 4 <= data.len() {
        data[score..score + 4].fill(0);
    }
    Ok(())
}

/// Header 0x03043003 starts with a version byte, the map ident (UID, collection, author), and the name; the rest is
/// kept as stored. Fields given as None keep their stored values.
fn rewrite_common_header(data: &[u8], uid: Option<&str>, name: Option<&str>, author: Option<&str>) -> Result<Vec<u8>> {
    let mut r = Reader::new(data);
    let version = r.u8()?;
    let keep = |id: RawId, text: Option<&str>| match text {
        Some(text) => RawId { index: string_flag(&id), text: Some(text.to_owned()) },
        None => id,
    };
    let stored_uid = keep(r.id_raw()?, uid);
    let collection = r.id_raw()?;
    let stored_author = keep(r.id_raw()?, author);
    let stored_name = r.string()?;
    let mut w = Writer::new();
    w.u8(version);
    w.id_raw(&stored_uid);
    w.id_raw(&collection);
    w.id_raw(&stored_author);
    w.string(name.unwrap_or(&stored_name));
    w.raw(&data[r.pos..]);
    Ok(w.bytes)
}

/// Header 0x03043005 is one XML string; its ident element carries the UID, name, and author
fn rewrite_xml_header(data: &[u8], attrs: &[(&str, &str)]) -> Result<Vec<u8>> {
    rewrite_xml_element(data, "ident", attrs)
}

/// Header 0x03043005's XML with attributes of one element replaced
fn rewrite_xml_element(data: &[u8], element: &str, attrs: &[(&str, &str)]) -> Result<Vec<u8>> {
    let xml = Reader::new(data).string()?;
    let Some(ident_at) = xml.find(&format!("<{element} ")) else { return format_err(format!("the XML header has no {element} element")) };
    let ident_end = ident_at + xml[ident_at..].find('>').unwrap_or(xml.len() - ident_at);
    let mut ident = xml[ident_at..ident_end].to_owned();
    for &(attr, value) in attrs {
        let key = format!(" {attr}=\"");
        let Some(at) = ident.find(&key) else { return format_err(format!("the XML {element} has no {attr}")) };
        let value_at = at + key.len();
        let value_end = value_at + ident[value_at..].find('"').unwrap_or(0);
        ident.replace_range(value_at..value_end, &xml_escape(value));
    }
    let mut w = Writer::new();
    w.string(&format!("{}{ident}{}", &xml[..ident_at], &xml[ident_end..]));
    Ok(w.bytes)
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// A 27-character UID like the ones the game makes, derived from a seed
pub fn make_uid(seed: u64) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut state = seed;
    (0..27)
        .map(|_| {
            // splitmix64
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            ALPHABET[((z ^ (z >> 31)) % ALPHABET.len() as u64) as usize] as char
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_counts_larger_than_the_data_are_an_error() {
        // Id version 3, three empty map IDs, no name, three empty decoration IDs, size, unlock, version 6, then
        // i32::MAX blocks with no data behind them
        let mut w = Writer::new();
        w.i32(3);
        for _ in 0..3 {
            w.u32(u32::MAX);
        }
        w.i32(0);
        for _ in 0..3 {
            w.u32(u32::MAX);
        }
        for v in [32, 40, 32, 0, 6, i32::MAX] {
            w.i32(v);
        }
        assert!(read_block_chunk(&mut Reader::new(&w.bytes), &w.bytes).is_err());
    }

    #[test]
    fn rewrites_the_xml_ident() {
        let mut w = Writer::new();
        w.string(r#"<header type="challenge"><ident uid="old" name="Old" author="me"/><desc envir="Stadium"/></header>"#);
        let out = rewrite_xml_header(&w.bytes, &[("uid", "fresh"), ("name", "A & B")]).unwrap();
        assert_eq!(
            Reader::new(&out).string().unwrap(),
            r#"<header type="challenge"><ident uid="fresh" name="A &amp; B" author="me"/><desc envir="Stadium"/></header>"#
        );
    }

    #[test]
    fn rewrites_the_common_header_and_keeps_the_rest() {
        let mut w = Writer::new();
        w.u8(5);
        w.id_text("old");
        w.id_raw(&RawId { index: 26, text: None });
        w.id_text("me");
        w.string("Old");
        w.raw(&[1, 2, 3]);
        let out = rewrite_common_header(&w.bytes, Some("fresh"), Some("New"), None).unwrap();
        let mut r = Reader::new(&out);
        assert_eq!(r.u8().unwrap(), 5);
        let ident = r.ident().unwrap();
        assert_eq!((ident.id.as_str(), ident.author.as_str()), ("fresh", "me"));
        assert_eq!(r.string().unwrap(), "New");
        assert_eq!(r.read(3).unwrap(), [1, 2, 3]);
    }

    fn span(id: u32, data_start: usize, end: usize) -> ChunkSpan {
        ChunkSpan { depth: 0, id, start: data_start - 4, data_start, end, skippable: true, read: true }
    }

    #[test]
    fn short_medal_chunks_are_an_error() {
        // Eight bytes of medals where sixteen belong
        let mut body = vec![0u8; 4 + 8];
        assert!(clear_medal_times(&mut body, &span(MEDALS, 4, 12)).is_err());

        // A tip whose length runs past its chunk into the next one, which must be left alone
        let mut w = gbx::Writer::new();
        w.u32(MEDALS_WITH_TIP);
        w.i32(10);
        w.raw(&[b'x'; 4]);
        let end = w.bytes.len();
        w.raw(&[7; 32]);
        let mut body = w.bytes;
        assert!(clear_medal_times(&mut body, &span(MEDALS_WITH_TIP, 4, end)).is_err());
        assert_eq!(&body[end..], &[7; 32]);
    }

    #[test]
    fn a_description_header_cut_before_its_times_is_an_error() {
        let mut data = vec![0x0b, 0, 0, 0, 0, 0x08, 0x52];
        assert!(clear_description_times(&mut data).is_err());
    }

    #[test]
    fn clears_the_description_headers_medal_times_and_author_score() {
        // ShortLOL's header 0x03043002 (version 11): medals 21.00, 17.00, 15.00, author 13.63, then cost 4236, and
        // the author score at byte 37
        let mut data = vec![
            0x0b, 0, 0, 0, 0, 0x08, 0x52, 0, 0, 0x68, 0x42, 0, 0, 0x98, 0x3a, 0, 0, 0x3e, 0x35, 0, 0, 0x8c, 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0x3e, 0x35, 0, 0, 0, 0, 0, 0,
        ];
        clear_description_times(&mut data).unwrap();
        let mut r = Reader::new(&data);
        r.read(5).unwrap();
        assert_eq!((0..4).map(|_| r.u32().unwrap()).collect::<Vec<_>>(), [u32::MAX; 4]);
        assert_eq!(r.u32().unwrap(), 4236, "the cost stays");
        assert_eq!(&data[37..41], &[0; 4]);
    }

    #[test]
    fn uids_look_like_the_games() {
        let uid = make_uid(7);
        assert_eq!(uid.len(), 27);
        assert!(uid.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(uid, make_uid(8));
    }
}
