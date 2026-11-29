//! The EnigmaXML document, its records indexed by the keys they reference
//! each other with.

use crate::details::{
    ArticAssign, CrossStaff, Floats, Gfhold, LyricAssign, LyricKind, StaffGroup, TupletDef,
};
use crate::entries::Entry;
use crate::error::Result;
use crate::others::{
    ArticDef, ClefDef, ClefList, FontName, FrameSpec, FretInst, InstUsed, MarkingCategory,
    MeasExprAssign, MeasSpec, MultiStaffInstGroup, SmartShape, StaffSpec, TextBlock, TextExprDef,
    TimeUpper,
};
use crate::texts::Texts;
use crate::xml::{self, Element};
use std::collections::HashMap;

/// The score's records. Linked parts' records (a non-zero `part`
/// attribute) aren't read: only the score is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Document {
    pub others: Others,
    pub details: Details,
    /// `<entries>`, by entnum.
    pub entries: HashMap<u32, Entry>,
    pub texts: Texts,
    /// The clef table (`options/clefOptions/clefDef`), by index. Empty if
    /// the file has none, in which case Finale's default table applies.
    pub clef_defs: HashMap<u32, ClefDef>,
}

/// The `<others>` records this crate reads.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Others {
    pub staff_specs: HashMap<u32, StaffSpec>,
    /// Every staff list's items, in document order.
    pub inst_used: Vec<InstUsed>,
    /// In measure order.
    pub meas_specs: Vec<MeasSpec>,
    /// By (cmper, inci).
    pub frame_specs: HashMap<(u32, u32), FrameSpec>,
    /// By (cmper, inci).
    pub clef_lists: HashMap<(u32, u32), ClefList>,
    pub font_names: HashMap<u32, FontName>,
    pub artic_defs: HashMap<u32, ArticDef>,
    /// By measure, in inci order.
    pub meas_expr_assigns: HashMap<u32, Vec<MeasExprAssign>>,
    pub text_expr_defs: HashMap<u32, TextExprDef>,
    pub marking_categories: HashMap<u32, MarkingCategory>,
    /// In document order.
    pub smart_shapes: Vec<SmartShape>,
    pub time_uppers: HashMap<u32, TimeUpper>,
    pub text_blocks: HashMap<u32, TextBlock>,
    /// Instruments on several staves.
    pub multi_staff_inst_groups: Vec<MultiStaffInstGroup>,
    /// Fretted instruments' strings, by id.
    pub fret_insts: HashMap<u32, FretInst>,
}

/// The `<details>` records this crate reads.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Details {
    /// By (staff, measure).
    pub gfholds: HashMap<(u32, u32), Gfhold>,
    /// By (staff, measure).
    pub floats: HashMap<(u32, u32), Floats>,
    /// By entry, in inci order.
    pub tuplet_defs: HashMap<u32, Vec<TupletDef>>,
    /// By entry, in inci order.
    pub artic_assigns: HashMap<u32, Vec<ArticAssign>>,
    /// Lyric syllables, by entry, in inci order.
    pub lyric_assigns: HashMap<u32, Vec<LyricAssign>>,
    /// Staff groups (brackets, braces), by id.
    pub staff_groups: Vec<StaffGroup>,
    /// Cross-staff notes, by entry.
    pub cross_staffs: HashMap<u32, Vec<CrossStaff>>,
}

/// Every `clefDef` under `e`, wherever its wrapper puts it.
fn collect_clef_defs(e: &Element, out: &mut HashMap<u32, ClefDef>) {
    for child in &e.children {
        if child.name == "clefDef" {
            if let Some(def) = ClefDef::read(child) {
                out.insert(def.index, def);
            }
        } else {
            collect_clef_defs(child, out);
        }
    }
}

/// A section's records that belong to the score (not a linked part).
fn records<'a>(root: &'a Element, section: &str) -> impl Iterator<Item = &'a Element> {
    root.child(section)
        .into_iter()
        .flat_map(|s| s.children.iter())
        .filter(|r| r.is_score_record())
}

impl Document {
    /// Parses EnigmaXML.
    pub fn parse(xml: &str) -> Result<Self> {
        Ok(Self::from_root(&xml::parse(xml)?))
    }

    fn from_root(root: &Element) -> Self {
        let mut doc = Document::default();
        let others = &mut doc.others;
        for record in records(root, "others") {
            match record.name.as_str() {
                "staffSpec" => {
                    let spec = StaffSpec::read(record);
                    others.staff_specs.insert(spec.cmper, spec);
                }
                "instUsed" => others.inst_used.push(InstUsed::read(record)),
                "measSpec" => others.meas_specs.push(MeasSpec::read(record)),
                "frameSpec" => {
                    let frame = FrameSpec::read(record);
                    others.frame_specs.insert((frame.cmper, frame.inci), frame);
                }
                "clefList" | "clefEnum" => {
                    let clef = ClefList::read(record);
                    others.clef_lists.insert((clef.cmper, clef.inci), clef);
                }
                "fontName" => {
                    let font = FontName::read(record);
                    // A nameless record leaves an earlier one in place.
                    if font.name.is_some() {
                        others.font_names.insert(font.cmper, font);
                    }
                }
                "articDef" => {
                    let def = ArticDef::read(record);
                    others.artic_defs.insert(def.cmper, def);
                }
                "measExprAssign" => {
                    let assign = MeasExprAssign::read(record);
                    others
                        .meas_expr_assigns
                        .entry(assign.cmper)
                        .or_default()
                        .push(assign);
                }
                "textExprDef" => {
                    let def = TextExprDef::read(record);
                    others.text_expr_defs.insert(def.cmper, def);
                }
                "smartShape" => others.smart_shapes.push(SmartShape::read(record)),
                // Marking categories are known by their `categoryType`.
                _ if record.child("categoryType").is_some() => {
                    if let Some(category) = MarkingCategory::read(record) {
                        others.marking_categories.insert(category.cmper, category);
                    }
                }
                "timeUpper" => {
                    let upper = TimeUpper::read(record);
                    others.time_uppers.insert(upper.cmper, upper);
                }
                "fretInst" => {
                    let inst = FretInst::read(record);
                    others.fret_insts.insert(inst.cmper, inst);
                }
                "multiStaffInstGroup" => {
                    let group = MultiStaffInstGroup::read(record);
                    if group.staff_nums.len() > 1 {
                        others.multi_staff_inst_groups.push(group);
                    }
                }
                "textBlock" => {
                    let block = TextBlock::read(record);
                    others.text_blocks.insert(block.cmper, block);
                }
                _ => {}
            }
        }
        let details = &mut doc.details;
        for record in records(root, "details") {
            match record.name.as_str() {
                "gfhold" => {
                    let hold = Gfhold::read(record);
                    details.gfholds.insert((hold.cmper1, hold.cmper2), hold);
                }
                "floats" => {
                    let floats = Floats::read(record);
                    details
                        .floats
                        .insert((floats.cmper1, floats.cmper2), floats);
                }
                "tupletDef" => {
                    let def = TupletDef::read(record);
                    details.tuplet_defs.entry(def.entnum).or_default().push(def);
                }
                "articAssign" => {
                    let assign = ArticAssign::read(record);
                    details
                        .artic_assigns
                        .entry(assign.entnum)
                        .or_default()
                        .push(assign);
                }
                "staffGroup" => details.staff_groups.push(StaffGroup::read(record)),
                "crossStaff" => {
                    let cross = CrossStaff::read(record);
                    details
                        .cross_staffs
                        .entry(cross.entnum)
                        .or_default()
                        .push(cross);
                }
                "lyrDataVerse" | "lyrDataChorus" | "lyrDataSection" => {
                    let kind = match record.name.as_str() {
                        "lyrDataVerse" => LyricKind::Verse,
                        "lyrDataChorus" => LyricKind::Chorus,
                        _ => LyricKind::Section,
                    };
                    let assign = LyricAssign::read(record, kind);
                    details
                        .lyric_assigns
                        .entry(assign.entnum)
                        .or_default()
                        .push(assign);
                }
                _ => {}
            }
        }
        for record in records(root, "entries").filter(|r| r.name == "entry") {
            if record.attr_u32("entnum").is_some() {
                let entry = Entry::read(record);
                doc.entries.insert(entry.entnum, entry);
            }
        }
        if let Some(options) = root.child("options") {
            collect_clef_defs(options, &mut doc.clef_defs);
        }
        let texts = &mut doc.texts;
        for record in records(root, "texts") {
            let text = record.text().to_string();
            match record.name.as_str() {
                "blockText" => {
                    if let Some(number) = record.attr_u32("number") {
                        texts.block_texts.insert(number, text);
                    }
                }
                "expression" => {
                    if let Some(number) = record.attr_u32("number") {
                        texts.expressions.insert(number, text);
                    }
                }
                "verse" | "chorus" | "section" => {
                    let kind = match record.name.as_str() {
                        "verse" => LyricKind::Verse,
                        "chorus" => LyricKind::Chorus,
                        _ => LyricKind::Section,
                    };
                    if let Some(number) = record.attr_u32("number") {
                        texts.lyrics.insert((kind, number), text);
                    }
                }
                "fileInfo" => {
                    if let Some(kind) = record.attr("type") {
                        texts.file_info.insert(kind.to_string(), text);
                    }
                }
                _ => {}
            }
        }
        doc.others
            .meas_specs
            .sort_unstable_by_key(|meas| meas.cmper);
        for assigns in doc.others.meas_expr_assigns.values_mut() {
            assigns.sort_by_key(|a| a.inci);
        }
        for defs in doc.details.tuplet_defs.values_mut() {
            defs.sort_by_key(|d| d.inci);
        }
        for assigns in doc.details.artic_assigns.values_mut() {
            assigns.sort_by_key(|a| a.inci);
        }
        for assigns in doc.details.lyric_assigns.values_mut() {
            assigns.sort_by_key(|a| a.inci);
        }
        doc
    }

    /// Scroll View's staff list (staff list 0): every staff, in score
    /// order. Staves listed but not defined are left out.
    pub fn score_staves(&self) -> Vec<u32> {
        let mut list: Vec<(u32, u32)> = self
            .others
            .inst_used
            .iter()
            .filter(|i| i.cmper == 0)
            .filter_map(|i| Some((i.inci, i.inst?)))
            .collect();
        list.sort_unstable();
        let mut staves: Vec<u32> = list
            .into_iter()
            .map(|(_, staff)| staff)
            .filter(|staff| self.others.staff_specs.contains_key(staff))
            .collect();
        staves.dedup();
        staves
    }

    /// The instruments written on several staves, each as its staves in
    /// score order (top first): the `multiStaffInstGroup`s, or in files
    /// without any, the staves a piano brace (`staffGroup`) joins. Staves
    /// not in the score's staff list are left out, as are groups whose
    /// staves aren't consecutive there or overlap an earlier group.
    pub fn multi_staff_instruments(&self) -> Vec<Vec<u32>> {
        let order = self.score_staves();
        let index = |staff: u32| order.iter().position(|&s| s == staff);
        let mut ranges: Vec<(usize, usize)> = if self.others.multi_staff_inst_groups.is_empty() {
            self.details
                .staff_groups
                .iter()
                .filter(|g| g.bracket_style == StaffGroup::PIANO_BRACE)
                .filter_map(|g| Some((index(g.start_inst)?, index(g.end_inst)?)))
                .collect()
        } else {
            self.others
                .multi_staff_inst_groups
                .iter()
                .filter_map(|g| {
                    let at: Vec<usize> = g
                        .staff_nums
                        .iter()
                        .map(|&s| index(s))
                        .collect::<Option<_>>()?;
                    let consecutive = at.windows(2).all(|w| w[1] == w[0] + 1);
                    consecutive.then(|| (at[0], at[at.len() - 1]))
                })
                .collect()
        };
        ranges.retain(|(a, b)| a < b);
        ranges.sort_unstable();
        let mut out: Vec<Vec<u32>> = Vec::new();
        let mut next = 0;
        for (a, b) in ranges {
            if a >= next {
                out.push(order[a..=b].to_vec());
                next = b + 1;
            }
        }
        out
    }

    /// The staff `entry`'s note `note_id` is drawn on, if crossed to
    /// another one.
    pub fn cross_staff(&self, entnum: u32, note_id: u32) -> Option<u32> {
        self.details
            .cross_staffs
            .get(&entnum)?
            .iter()
            .find(|c| c.note_id == note_id)
            .map(|c| c.staff)
    }

    /// A text block's Enigma string.
    pub fn text_block(&self, block: u32) -> Option<&str> {
        let id = self.others.text_blocks.get(&block)?.text_id;
        self.texts.block_texts.get(&id).map(String::as_str)
    }

    /// A `fileInfo` text's Enigma string (`title`, `composer`, ...).
    pub fn file_info(&self, kind: &str) -> Option<&str> {
        self.texts.file_info.get(kind).map(String::as_str)
    }

    /// A text expression's Enigma string, by `textExprDef` id.
    pub fn text_expression(&self, def: u32) -> Option<&str> {
        let key = self.others.text_expr_defs.get(&def)?.text_id_key;
        self.texts.expressions.get(&key).map(String::as_str)
    }

    /// The syllable a lyric assignment sings: its text's `syll`th.
    pub fn lyric_syllable(
        &self,
        assign: &crate::details::LyricAssign,
    ) -> Option<crate::texts::Syllable> {
        let text = self.texts.lyrics.get(&(assign.kind, assign.lyric_number))?;
        crate::texts::syllables(text)
            .into_iter()
            .nth(assign.syll.checked_sub(1)? as usize)
    }

    /// A text expression's definition and its category type
    /// (`rehearsalMarks`, ...), if it has one.
    pub fn expression_category(&self, def: u32) -> Option<&str> {
        let def = self.others.text_expr_defs.get(&def)?;
        let category = self.others.marking_categories.get(&def.category_id)?;
        Some(category.category_type.as_str())
    }

    /// A font family by `fontName` id.
    pub fn font_name(&self, id: u32) -> Option<&str> {
        self.others.font_names.get(&id)?.name.as_deref()
    }

    /// The first clef of a clef list.
    pub fn clef_list(&self, id: u32) -> Option<&ClefList> {
        self.others.clef_lists.get(&(id, 0))
    }

    /// A frame's entries in time order, walked through their `next` links
    /// (entry numbers aren't in time order once a score has been edited).
    pub fn frame_entries(&self, frame: u32) -> Vec<&Entry> {
        // Files from old Finale versions keep the range in inci 1, with
        // inci 0 holding a pickup's start offset.
        let Some(spec) = (0..2)
            .filter_map(|inci| self.others.frame_specs.get(&(frame, inci)))
            .find(|f| f.start_entry.is_some())
        else {
            return Vec::new();
        };
        let end = spec.end_entry;
        let mut id = spec.start_entry.unwrap_or(0);
        let mut entries = Vec::new();
        while let Some(entry) = self.entries.get(&id) {
            entries.push(entry);
            // The length check guards against a corrupt cyclic chain.
            if id == end || entries.len() > self.entries.len() {
                break;
            }
            id = entry.next;
        }
        entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<finale version="27.4" xmlns="http://www.makemusic.com/2012/finale">
  <options>
    <clefOptions>
      <clefDef index="0"><adjust>-10</adjust><clefChar>57424</clefChar></clefDef>
      <clefDef index="1"><adjust>-4</adjust><clefChar>57436</clefChar></clefDef>
    </clefOptions>
  </options>
  <others>
    <clefList cmper="5" inci="1"><clef>3</clef><xEduPos>2048</xEduPos></clefList>
    <frameSpec cmper="1" inci="0"><startEntry>1</startEntry><endEntry>3</endEntry></frameSpec>
    <instUsed cmper="0" inci="1"><inst>2</inst></instUsed>
    <instUsed cmper="0" inci="0"><inst>1</inst></instUsed>
    <instUsed cmper="0" inci="2"><inst>9</inst></instUsed>
    <staffSpec cmper="1"><fullName>4</fullName><defaultClef>3</defaultClef></staffSpec>
    <staffSpec cmper="2"/>
    <measSpec cmper="2"><beats>3</beats><divbeat>1024</divbeat><abbrvTime/></measSpec>
    <measSpec cmper="1"><beats>4</beats><divbeat>1024</divbeat><keySig><key>253</key></keySig></measSpec>
    <textBlock cmper="4"><textID>7</textID></textBlock>
    <fretInst cmper="1"><string><pitch>64</pitch></string><string><pitch>59</pitch><nutOffset>2</nutOffset></string></fretInst>
    <multiStaffInstGroup cmper="1"><staffNum1>2</staffNum1><staffNum2>9</staffNum2></multiStaffInstGroup>
    <markingsCategory cmper="6"><categoryType>rehearsalMarks</categoryType></markingsCategory>
    <textExprDef cmper="3"><textIDKey>3</textIDKey><categoryID>6</categoryID><rehearsalMarkStyle>letters</rehearsalMarkStyle></textExprDef>
  </others>
  <details>
    <gfhold cmper1="1" cmper2="1"><clefID>3</clefID><frame1>1</frame1></gfhold>
    <gfhold cmper1="1" cmper2="1" part="1" shared="false"><clefID>0</clefID></gfhold>
    <staffGroup cmper1="0" cmper2="1"><startInst>1</startInst><endInst>2</endInst><bracket><id>3</id></bracket></staffGroup>
    <crossStaff entnum="1" inci="0"><noteID>1</noteID><instrument>2</instrument></crossStaff>
    <lyrDataVerse entnum="1" inci="0"><lyricNumber>1</lyricNumber><syll>2</syll><wext>96</wext></lyrDataVerse>
  </details>
  <entries>
    <entry entnum="3" prev="1" next="0"><dura>1024</dura><isValid/><graceNote/><slashGrace/><beam/></entry>
    <entry entnum="1" prev="0" next="3"><dura>1024</dura><isValid/><isNote/>
      <note id="1"><harmLev>2</harmLev><tieStart/></note></entry>
  </entries>
  <texts>
    <blockText number="7">^fontid(1)Flute</blockText>
    <fileInfo type="title">Song</fileInfo>
    <verse number="1">^font(Times)Hal-le - lu-ja</verse>
  </texts>
</finale>"#;

    #[test]
    fn indexes_records() {
        let doc = Document::parse(XML).unwrap();
        assert_eq!(doc.score_staves(), vec![1, 2]);
        let measures: Vec<u32> = doc.others.meas_specs.iter().map(|m| m.cmper).collect();
        assert_eq!(measures, vec![1, 2]);
        assert_eq!(
            doc.others.meas_specs[0].key_sig.unwrap().linear(),
            Some((-3, false))
        );
        assert_eq!(doc.others.staff_specs[&1].default_clef, 3);
        // The score's gfhold, not linked part 1's.
        let hold = &doc.details.gfholds[&(1, 1)];
        assert_eq!(hold.clef_id, 3);
        assert_eq!(hold.frames, [1, 0, 0, 0]);
        let entries: Vec<u32> = doc.frame_entries(1).iter().map(|e| e.entnum).collect();
        assert_eq!(entries, vec![1, 3]);
        let note = doc.entries[&1].notes[0];
        assert_eq!((note.harm_lev, note.tie_start), (2, true));
        assert!(doc.entries[&3].is_rest());
        assert!(doc.entries[&3].slash_grace);
        assert!(doc.others.meas_specs[1].abbrv_time);
        assert_eq!(doc.others.clef_lists[&(5, 1)].x_edu_pos, 2048);
        let alto = doc.clef_defs[&1];
        assert_eq!((alto.clef_char, alto.middle_c_pos), (0xE05C, -4));
        assert_eq!(doc.text_block(4), Some("^fontid(1)Flute"));
        assert_eq!(doc.expression_category(3), Some("rehearsalMarks"));
        let assign = doc.details.lyric_assigns[&1][0];
        assert_eq!(assign.wext, 96);
        let syllable = doc.lyric_syllable(&assign).unwrap();
        assert_eq!(
            (syllable.text.as_str(), syllable.hyphen_after),
            ("le", true)
        );
        assert_eq!(doc.file_info("title"), Some("Song"));
        assert_eq!(doc.cross_staff(1, 1), Some(2));
        let strings = &doc.others.fret_insts[&1].strings;
        assert_eq!((strings[0].pitch, strings[1].nut_offset), (64, 2));
        assert!(doc.entries[&3].beam);
        assert_eq!(doc.cross_staff(1, 2), None);
        assert_eq!(doc.details.staff_groups[0].bracket_style, 3);
        // Staff 9 isn't defined, so the instrument group doesn't hold.
        assert!(doc.multi_staff_instruments().is_empty());
    }

    #[test]
    fn finds_multi_staff_instruments() {
        let mut doc = Document::parse(XML).unwrap();
        doc.others.multi_staff_inst_groups.clear();
        // Without instrument groups, the piano brace joins staves 1 and 2.
        assert_eq!(doc.multi_staff_instruments(), vec![vec![1, 2]]);
        doc.others
            .multi_staff_inst_groups
            .push(MultiStaffInstGroup {
                cmper: 2,
                staff_nums: vec![1, 2],
            });
        doc.details.staff_groups.clear();
        assert_eq!(doc.multi_staff_instruments(), vec![vec![1, 2]]);
    }
}
