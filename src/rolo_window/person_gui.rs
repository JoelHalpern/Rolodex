use crate::person_model::{AssocList, Person};
use crate::rolo_window::{MainPanelEnum, Message, RoloGuiState};
use crate::rolodex_model::{LabeledStrings, PersonIDName, RolodexBase};
use iced::widget::{
    button, column, combo_box, pick_list, row, scrollable, text, text_editor,
    text_input,
};
use iced::widget::Column;
use iced::Element;
use std::collections::HashMap;

// the various messages related to people
#[derive(Debug, Clone)]
pub enum PeopleMessage {
    PeopleButtonPressed,
    UseActivePeople,
    UseArchivePeople,
    AddPerson,
    ViewPerson(usize),
    EditPerson(usize),
    DelPerson(usize),
    ArchivePerson(usize),
    UnArchivePerson(usize),
    Search(String),
    NameEntry(String),
    DelShortLabelVal(usize, usize, usize),
    DelLongLabelVal(usize, usize, usize),
    ModifyShortLabelVal(usize, usize, usize, String),
    ModifyLongLabelVal(usize, usize, usize, text_editor::Action),
    AddShortLabelVal,
    AddLongLabelVal,
    ShortLabelInput(String),
    LongLabelInput(text_editor::Action),
    ChooseNewShortLabel(String),
    ChooseNewLongLabel(String),
    DelAssoc(usize, usize),
    ChooseAssoc(String),
    AssocTargetPerson(PersonIDName),
    AddAssoc,
    SavePerson,
    CancelPerson,
}

// the people aprt of the iced gui state
#[derive(Debug, Clone)]
pub struct PeopleGuiState {
    individual: bool,
    pid: Option<usize>,
    edit: bool,
    search: String,
    archives: bool,
    short_label_list: Vec<String>,
    long_label_list: Vec<String>,
    label_to_cat: HashMap<String, String>,
    person: PersonDataHolder,
}

impl Default for PeopleGuiState {
    fn default() -> Self {
        PeopleGuiState {
            individual: false,
            pid: None,
            edit: false,
            search: "".to_string(),
            archives: false,
            short_label_list: Vec::new(),
            long_label_list: Vec::new(),
            label_to_cat: HashMap::new(),
            person: PersonDataHolder::default(),
        }
    }
}

impl PeopleGuiState {
    // to get the people gui state back where it needs to be
    pub fn clean(&mut self) {
        self.individual = false;
        self.pid = None;
        self.edit = false;
        self.search = "".to_string();
        self.archives = false;
        self.person.clean();
    }

    // fill in the two label lists, and the reverse list to
    // get to a category from a label
    // from the information in the rolodex
    pub fn mk_indices(&mut self, rolo: &RolodexBase) {
        self.short_label_list = Vec::new();
        self.long_label_list = Vec::new();
        self.label_to_cat = HashMap::new();

        for cstr in rolo.short_cat_iter() {
            for label in rolo.cat_label_iter(cstr.clone()) {
                self.short_label_list.push(label.clone());
                self.label_to_cat.insert(label.clone(), cstr.clone());
            }
        }
        for cstr in rolo.long_cat_iter() {
            for label in rolo.cat_label_iter(cstr.clone()) {
                self.long_label_list.push(label.clone());
                self.label_to_cat.insert(label.clone(), cstr.clone());
            }
        }
    }
}

// the gui state block when handling, a single person,
// mirroring the data from the person so that the gui can manipulate it
// and control when it is applied to the rolodex
#[derive(Debug, Clone)]
pub struct PersonDataHolder {
    name: String,
    short_data: Vec<CatLabelStrings>,
    long_data: Vec<CatLabeledContent>,
    assocs: Vec<AssocList>,
    selected_short_label: String,
    short_val_entry: String,
    short_pick: Option<String>,
    selected_long_label: String,
    long_val_entry: text_editor::Content,
    long_pick: Option<String>,
    assoc_pick: Option<String>,
    assoc_person: Option<PersonIDName>,
    assoc_person_picker: combo_box::State<PersonIDName>,
}

impl Default for PersonDataHolder {
    fn default() -> Self {
        PersonDataHolder {
            name: "".to_string(),
            short_data: Vec::new(),
            long_data: Vec::new(),
            assocs: Vec::new(),
            selected_short_label: "".to_string(),
            short_val_entry: "".to_string(),
            short_pick: None,
            selected_long_label: "".to_string(),
            long_val_entry: text_editor::Content::new(),
            long_pick: None,
            assoc_pick: None,
            assoc_person: None,
            assoc_person_picker: combo_box::State::new(Vec::new()),
        }
    }
}

impl PersonDataHolder {
    // clean up the person data holder when changing contexts
    fn clean(&mut self) {
        self.name = "".to_string();
        self.short_data = Vec::new();
        self.long_data = Vec::new();
        self.assocs = Vec::new();
        self.selected_short_label = "".to_string();
        self.short_val_entry = "".to_string();
        self.short_pick = None;
        self.selected_long_label = "".to_string();
        self.long_val_entry = text_editor::Content::new();
        self.long_pick = None;
        self.assoc_pick = None;
        self.assoc_person = None;
        self.assoc_person_picker = combo_box::State::new(Vec::new());
    }

    // create a persondataholder from an identified person in the rolodex
    fn from_person(rolo: &RolodexBase, id: usize) -> Self {
        let p = rolo.get_person(id);
        match p {
            None => PersonDataHolder::default(),
            Some(per) => PersonDataHolder {
                name: per.name().clone(),
                short_data: make_cat_label_val(rolo, rolo.short_cat_iter(), per),
                long_data: make_cat_label_content(rolo, rolo.long_cat_iter(), per),
                assocs: per.assocs_iter().collect(),
                selected_short_label: "".to_string(),
                short_val_entry: "".to_string(),
                short_pick: None,
                selected_long_label: "".to_string(),
                long_val_entry: text_editor::Content::new(),
                long_pick: None,
                assoc_pick: None,
                assoc_person: None,
                assoc_person_picker: combo_box::State::new(
                    rolo.filtersort_peoplenames_withid(&"".to_string()),
                ),
            },
        }
    }

    // create a person from teh data in the persondataholder
    fn to_person(&self) -> Person {
        let sd: Vec<_> = self
            .short_data
            .iter()
            .map(|cls| cls.labelstrs.clone())
            .collect::<Vec<_>>()
            .into_iter()
            .flatten()
            .collect();
        let ld: Vec<_> = self
            .long_data
            .iter()
            .map(|clc| {
                clc.labeled_content.iter().map(|lc| LabeledStrings {
                    label: lc.label.clone(),
                    strings: lc
                        .content
                        .iter()
                        .map(|cont| cont.text())
                        .collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flatten()
            .collect();
        Person::build(self.name.clone(), &self.assocs, &sd, &ld)
    }
}

// structure to hold a category name, and the list of labels,
// with each label having a list of vallues
#[derive(Debug, Clone)]
pub struct CatLabelStrings {
    pub cat: String,
    pub labelstrs: Vec<LabeledStrings>,
}

// construct the Vector of CatLabelStrings from the information in a person
// This only handles the information in the short labels of a person, for
// use with a text_input widget
fn make_cat_label_val<'a>(
    rolo: &RolodexBase,
    argstrings: impl IntoIterator<Item = &'a String>,
    person: &Person,
) -> Vec<CatLabelStrings> {
    let mut clvs = Vec::<CatLabelStrings>::new();
    for cat in argstrings {
        let mut ls = Vec::<LabeledStrings>::new();
        for label in rolo.cat_label_iter(cat.to_string()) {
            if person.check_annot(label) && !person.get_annots(label).unwrap().is_empty() {
                ls.push(LabeledStrings {
                    label: label.clone(),
                    strings: person.get_annots(label).unwrap(),
                });
            }
        }
        if !ls.is_empty() {
            ls.sort_by(|ls1, ls2| (*ls1.label).cmp(&ls2.label));
            clvs.push(CatLabelStrings {
                cat: cat.to_string(),
                labelstrs: ls,
            });
        }
    }
    clvs.sort_by(|cls1, cls2| (*cls1.cat).cmp(&cls2.cat));
    clvs
}

// construct a Vector of CatLabelCOntents from the information in a person
// uses content as these are long labels whose values are to be managed
// with a text_editor widget
fn make_cat_label_content<'a>(
    rolo: &RolodexBase,
    argstrings: impl IntoIterator<Item = &'a String>,
    person: &Person,
) -> Vec<CatLabeledContent> {
    let mut clvc = Vec::<CatLabeledContent>::new();
    for cat in argstrings {
        let mut ls = Vec::<LabeledContent>::new();
        for label in rolo.cat_label_iter(cat.to_string()) {
            if person.check_annot(label) && !person.get_annots(label).unwrap().is_empty() {
                ls.push(LabeledContent {
                    label: label.clone(),
                    content: person
                        .get_annots(label)
                        .unwrap()
                        .iter()
                        .map(|instr| text_editor::Content::with_text(instr))
                        .collect(),
                });
            }
        }
        if !ls.is_empty() {
            clvc.push(CatLabeledContent {
                cat: cat.to_string(),
                labeled_content: ls,
            });
        }
    }
    clvc.sort_by(|cls1, cls2| (*cls1.cat).cmp(&cls2.cat));
    clvc
}

// the update method to handle people related messages
pub fn person_update(
    guistate: &mut RoloGuiState,
    message: PeopleMessage,
) -> iced::Task<Message> {
    match message {
        PeopleMessage::PeopleButtonPressed => {
            guistate.main_state.panel_state = MainPanelEnum::People;
            guistate.people.individual = false;
            guistate.people.pid = None;
            if let Some(rolo) = &guistate.rolodex {
                guistate.people.mk_indices(rolo);
            } else {
                guistate.people.label_to_cat = HashMap::new();
            }
        }
        PeopleMessage::UseActivePeople => guistate.people.archives = false,
        PeopleMessage::UseArchivePeople => guistate.people.archives = true,
        PeopleMessage::AddPerson => {
            guistate.people.individual = true;
            guistate.people.pid = None;
            guistate.people.edit = true;
            let rolo = &guistate.rolodex.as_ref().unwrap();
            guistate.people.person.assoc_person_picker =
                combo_box::State::new(rolo.filtersort_peoplenames_withid(&"".to_string()));
        }
        PeopleMessage::ViewPerson(id) => {
            guistate.people.individual = true;
            guistate.people.pid = Some(id);
            guistate.people.edit = false;
            guistate.people.person =
                PersonDataHolder::from_person(guistate.rolodex.as_ref().unwrap(), id);
        }
        PeopleMessage::EditPerson(id) => {
            guistate.people.individual = true;
            guistate.people.pid = Some(id);
            guistate.people.edit = true;
            guistate.people.person =
                PersonDataHolder::from_person(guistate.rolodex.as_ref().unwrap(), id);
        }
        PeopleMessage::DelPerson(id) => {
            if let Some(dex) = &mut guistate.rolodex {
		if dex.check_noref(id) {
                    guistate.database_dirty = true;
                    (*dex).remove_person_entry(id);
		} else {
		    guistate.messageline = Err("Still references to person you attempted to delete".to_string());
		}
            }
        }
        PeopleMessage::UnArchivePerson(id) => {
            if let Some(dex) = &mut guistate.rolodex {
                guistate.database_dirty = true;
                (*dex).unarchive_person(id);
            }
        }
        PeopleMessage::ArchivePerson(id) => {
            if let Some(dex) = &mut guistate.rolodex {
                guistate.database_dirty = true;
                (*dex).archive_person(id);
            }
        }
        PeopleMessage::Search(instr) => guistate.people.search = instr.trim().to_string(),
        PeopleMessage::SavePerson => {
            let pers = guistate.people.person.to_person();
            match guistate.people.pid {
                None => {
                    guistate.rolodex.as_mut().unwrap().add_person(pers);
                }
                Some(id) => guistate.rolodex.as_mut().unwrap().replace_person(id, pers),
            }
            guistate.people.clean();
	    guistate.database_dirty = true;
            guistate.mainpanel_dirty = false;
        }
        PeopleMessage::CancelPerson => {
            guistate.people.clean();
            guistate.mainpanel_dirty = false;
        }
        PeopleMessage::NameEntry(instr) => {
            guistate.people.person.name = instr;
            guistate.mainpanel_dirty = true;
        }
        PeopleMessage::DelShortLabelVal(catidx, lidx, validx) => {
            guistate.people.person.short_data[catidx].labelstrs[lidx]
                .strings
                .remove(validx);
            guistate.mainpanel_dirty = true;
        }
        PeopleMessage::DelLongLabelVal(catidx, lidx, validx) => {
            guistate.people.person.long_data[catidx].labeled_content[lidx]
                .content
                .remove(validx);
            guistate.mainpanel_dirty = true;
        }
        PeopleMessage::ModifyShortLabelVal(catidx, lidx, validx, newval) => {
            let val = newval.clone().trim().to_string();
            if !val.is_empty() {
                guistate.people.person.short_data[catidx].labelstrs[lidx].strings[validx] =
                    val.clone();
                guistate.mainpanel_dirty = true;
            }
        }
        PeopleMessage::ModifyLongLabelVal(catidx, lidx, validx, act) => {
	    guistate.mainpanel_dirty = guistate.mainpanel_dirty || act.is_edit();
            guistate.people.person.long_data[catidx].labeled_content[lidx].content[validx]
                .perform(act);
        }
        PeopleMessage::ChooseNewShortLabel(lstr) => guistate.people.person.short_pick = Some(lstr),
        PeopleMessage::ChooseNewLongLabel(lstr) => guistate.people.person.long_pick = Some(lstr),
        PeopleMessage::AddShortLabelVal => {
            if !guistate.people.person.short_val_entry.is_empty() {
                let valstr = guistate.people.person.short_val_entry.clone();
                guistate.people.person.short_val_entry = "".to_string();
                if let Some(label) = &guistate.people.person.short_pick {
                    match guistate.people.label_to_cat.get(label) {
                        None => (),
                        Some(cname) => {
                            let mut found = false;
                            let mut cidx = 0;

                            for (idx, cls) in guistate.people.person.short_data.iter().enumerate() {
                                if cls.cat == *cname {
                                    found = true;
                                    cidx = idx;
                                    break;
                                }
                            }

                            if !found {
                                guistate.people.person.short_data.push(CatLabelStrings {
                                    cat: cname.clone(),
                                    labelstrs: vec![LabeledStrings {
                                        label: label.clone(),
                                        strings: vec![valstr.clone()],
                                    }],
                                })
                            } else {
                                let mut lidx = 0;
                                found = false;

                                for (idx, ls) in guistate.people.person.short_data[cidx]
                                    .labelstrs
                                    .iter()
                                    .enumerate()
                                {
                                    if ls.label == *label {
                                        found = true;
                                        lidx = idx;
                                        break;
                                    }
                                }

                                if !found {
                                    guistate.people.person.short_data[cidx].labelstrs.push(
                                        LabeledStrings {
                                            label: label.clone(),
                                            strings: vec![valstr],
                                        },
                                    )
                                } else {
                                    guistate.people.person.short_data[cidx].labelstrs[lidx]
                                        .strings
                                        .push(valstr);
                                }
                            }
                            guistate.mainpanel_dirty = true;
                        }
                    }
                }
            }
        }
        PeopleMessage::ShortLabelInput(valstr) => {
            let val = valstr.clone().trim().to_string();
            if !val.is_empty() {
                guistate.people.person.short_val_entry = val.clone();
                guistate.mainpanel_dirty = true;
            }
        }
        PeopleMessage::LongLabelInput(act) => guistate.people.person.long_val_entry.perform(act),
        PeopleMessage::AddLongLabelVal => {
            let content = guistate.people.person.long_val_entry.clone();
            guistate.people.person.long_val_entry = text_editor::Content::new();
            if !content.text().is_empty() {
                if let Some(label) = &guistate.people.person.long_pick {
                    match guistate.people.label_to_cat.get(label) {
                        None => (),
                        Some(cname) => {
                            let mut found = false;
                            let mut cidx = 0;

                            for (idx, cls) in guistate.people.person.long_data.iter().enumerate() {
                                if cls.cat == *cname {
                                    found = true;
                                    cidx = idx;
                                    break;
                                }
                            }

                            if !found {
                                guistate.people.person.long_data.push(CatLabeledContent {
                                    cat: cname.clone(),
                                    labeled_content: vec![LabeledContent {
                                        label: label.clone(),
                                        content: vec![content.clone()],
                                    }],
                                })
                            } else {
                                let mut lidx = 0;
                                found = false;

                                for (idx, lc) in guistate.people.person.long_data[cidx]
                                    .labeled_content
                                    .iter()
                                    .enumerate()
                                {
                                    if lc.label == *label {
                                        found = true;
                                        lidx = idx;
                                        break;
                                    }
                                }

                                if !found {
                                    guistate.people.person.long_data[cidx].labeled_content.push(
                                        LabeledContent {
                                            label: label.clone(),
                                            content: vec![content.clone()],
                                        },
                                    )
                                } else {
                                    guistate.people.person.long_data[cidx].labeled_content[lidx]
                                        .content
                                        .push(content.clone());
                                }
                            }
                            guistate.mainpanel_dirty = true;
                        }
                    }
                }
            }
        }
        PeopleMessage::DelAssoc(associdx, pid) => {
            guistate.people.person.assocs[associdx].remove_assoc(pid);
            guistate.mainpanel_dirty = true;
        }
        PeopleMessage::AddAssoc => {
            let mut found = false;
            let newassoc = guistate.people.person.assoc_pick.as_ref().unwrap().clone();
            for assoc in guistate.people.person.assocs.iter_mut() {
                if assoc.label == newassoc {
                    assoc
                        .assocs
                        .push(guistate.people.person.assoc_person.as_ref().unwrap().id);
                    found = true;
                    break;
                }
            }
            if !found && !newassoc.is_empty() {
                guistate.people.person.assocs.push(AssocList {
                    label: newassoc,
                    assocs: vec![guistate.people.person.assoc_person.as_ref().unwrap().id],
                })
            }
            guistate.mainpanel_dirty = true;
        }
        PeopleMessage::ChooseAssoc(assoc) => {
            guistate.people.person.assoc_pick = Some(assoc);
            guistate.mainpanel_dirty = true;
        }
        PeopleMessage::AssocTargetPerson(pidn) => {
            guistate.people.person.assoc_person = Some(pidn);
            guistate.mainpanel_dirty = true;
        }
    }
    iced::Task::none()
}

// the panel to either call a function to display a lsit of people, or
// display a single person, allowing for whether editing is to be performed
pub fn people_panel(guistate: &RoloGuiState) -> Column<'_, Message> {
    let rolo = &guistate.rolodex.as_ref().unwrap();

    if !guistate.people.individual {
        people_list_panel(rolo, &guistate.people)
    } else {
        let namerow = if guistate.people.edit {
            row![
                text("Name: "),
                text_input(&guistate.people.person.name, &guistate.people.person.name)
                    .on_input(|instr| Message::PeopleMessages(PeopleMessage::NameEntry(instr)))
            ]
        } else {
            row![text("Name: "), text(guistate.people.person.name.clone())]
        };
        let shortcol = column(guistate.people.person.short_data.iter().enumerate().map(
            |(cidx, cls)| {
                column![
                    text(cls.cat.clone()),
                    column(cls.labelstrs.iter().enumerate().map(|(lidx, ls)| {
                        column![
                            row![text("    "), text(ls.label.clone())],
                            pers_val_block(&ls.strings, cidx, lidx, guistate.people.edit),
                        ]
                        .into()
                    }))
                ]
                .into()
            },
        ));
        let longcol = column(guistate.people.person.long_data.iter().enumerate().map(
            |(cidx, clc)| {
                column![
                    text(clc.cat.clone()),
                    column(clc.labeled_content.iter().enumerate().map(|(lidx, lc)| {
                        column![
                            row![text("    "), text(lc.label.clone())],
                            pers_content_block(&lc.content, cidx, lidx, guistate.people.edit),
                        ]
                        .into()
                    }))
                ]
                .into()
            },
        ));
        let assoccol = column(guistate.people.person.assocs.iter().enumerate().map(
            |(aidx, assocl)| {
                column![
                    text(assocl.label.clone()),
                    column(assocl.assocs.iter().map(|pidx| {
                        row![
                            text("    "),
                            text(
                                guistate
                                    .rolodex
                                    .as_ref()
                                    .unwrap()
                                    .get_person(*pidx)
                                    .unwrap()
                                    .name()
                            ),
                            if guistate.people.edit {
                                button("Del").style(button::danger).on_press(
                                    Message::PeopleMessages(PeopleMessage::DelAssoc(aidx, *pidx)),
                                )
                            } else {
                                button("Del")
                            },
                        ]
                        .into()
                    }))
                ]
                .into()
            },
        ));
        let saverow = if guistate.people.edit
            && guistate.mainpanel_dirty
            && !guistate.people.person.name.is_empty()
        {
            row![
                button("Save").on_press(Message::PeopleMessages(PeopleMessage::SavePerson)),
                button("Cancel")
                    .on_press(Message::PeopleMessages(PeopleMessage::CancelPerson))
                    .style(button::danger)
            ]
        } else {
            row![
                button("Save"),
                button("Cancel")
                    .on_press(Message::PeopleMessages(PeopleMessage::CancelPerson))
                    .style(button::danger)
            ]
        };
        column![
            namerow,
            shortcol,
            pers_short_picker(
                &guistate.people.short_label_list,
                &guistate.people.person.short_pick,
                &guistate.people.person.short_val_entry,
                guistate.people.edit,
            ),
            longcol,
            pers_content_picker(
                &guistate.people.long_label_list,
                &guistate.people.person.long_pick,
                &guistate.people.person.long_val_entry,
                guistate.people.edit,
            ),
            assoccol,
            pers_assoc_picker(
                guistate.rolodex.as_ref().unwrap().assoc_label_list(),
                &guistate.people.person.assoc_pick,
                &guistate.people.person.assoc_person_picker,
                &guistate.people.person.assoc_person,
                guistate.people.edit,
            ),
            saverow,
        ]
    }
}

// display a list of all the people (either just active or just archvied),
// with a filter search box applied
fn people_list_panel<'a>(rolo: &'a RolodexBase, pstate: &'a PeopleGuiState) -> Column<'a, Message> {
    let pnames = if pstate.archives {
        rolo.filtersort_archivednames_withid(&pstate.search)
    } else {
        rolo.filtersort_peoplenames_withid(&pstate.search)
    };
    let r1 = row![
        text("Archived People "),
        button("Use Active").on_press(Message::PeopleMessages(PeopleMessage::UseActivePeople)),
        button("Use Archive"),
    ];
    let r2 = row![
        text("Active People"),
        button("Use Active"),
        button("Use Archive").on_press(Message::PeopleMessages(PeopleMessage::UseArchivePeople)),
        button("Add").on_press(Message::PeopleMessages(PeopleMessage::AddPerson)),
    ];

    if pstate.archives {
        column![
            r1,
            row![
                text("Search: "),
                text_input("", &pstate.search)
                    .on_input(|instr| Message::PeopleMessages(PeopleMessage::Search(instr))),
            ],
            scrollable(
                column(pnames.iter().map(|pidn| {
                    row![
                        button("View")
                            .on_press(Message::PeopleMessages(PeopleMessage::ViewPerson(pidn.id))),
                        text(pidn.name.clone()),
                        button("Edit"),
                        button("Del"),
                        button("unarchive").on_press(Message::PeopleMessages(
                            PeopleMessage::UnArchivePerson(pidn.id)
                        ))
                    ]
                    .spacing(2)
                    .into()
                }))
                .spacing(2)
            ),
        ]
    } else {
        column![
            r2,
            row![
                text("Search: "),
                text_input("", &pstate.search)
                    .on_input(|instr| Message::PeopleMessages(PeopleMessage::Search(instr))),
            ],
            scrollable(
                column(pnames.iter().map(|pidn| {
                    row![
                        button("View")
                            .on_press(Message::PeopleMessages(PeopleMessage::ViewPerson(pidn.id))),
                        text(pidn.name.clone()),
                        button("Edit")
                            .on_press(Message::PeopleMessages(PeopleMessage::EditPerson(pidn.id))),
                        button("Del")
                            .on_press(Message::PeopleMessages(PeopleMessage::DelPerson(pidn.id)))
                            .style(iced::widget::button::danger),
                        button("archive").on_press(Message::PeopleMessages(
                            PeopleMessage::ArchivePerson(pidn.id)
                        ))
                    ]
                    .spacing(2)
                    .into()
                }))
                .spacing(2)
            ),
        ]
    }
}

// display the values for a short label
fn pers_val_block<'a>(
    strings: &'a [String],
    cidx: usize,
    lidx: usize,
    edit: bool,
) -> Element<'a, Message> {
    column(strings.iter().enumerate().map(|(vidx, vstr)| {
        if !edit {
            row![text("        "), text(vstr.clone())].into()
        } else {
            row![
                text("        "),
                text_input("", &(strings[vidx])).on_input(move |instr| Message::PeopleMessages(
                    PeopleMessage::ModifyShortLabelVal(cidx, lidx, vidx, instr.clone())
                )),
                button("Del")
                    .style(button::danger)
                    .on_press(Message::PeopleMessages(PeopleMessage::DelShortLabelVal(
                        cidx, lidx, vidx
                    ))),
            ]
            .into()
        }
    }))
    .into()
}

// display the mult-line values for a long label
fn pers_content_block<'a>(
    content: &'a [text_editor::Content],
    cidx: usize,
    lidx: usize,
    edit: bool,
) -> Element<'a, Message> {
    column(content.iter().enumerate().map(|(vidx, vstr)| {
        if !edit {
            row![
                text("        "),
                text(vstr.text().clone()).wrapping(text::Wrapping::Word)
            ]
            .into()
        } else {
            row![
                text("        "),
                text_editor(vstr)
                    .placeholder("")
                    .on_action(move |act| Message::PeopleMessages(
                        PeopleMessage::ModifyLongLabelVal(cidx, lidx, vidx, act)
                    )),
                button("Del")
                    .style(button::danger)
                    .on_press(Message::PeopleMessages(PeopleMessage::DelLongLabelVal(
                        cidx, lidx, vidx
                    ))),
            ]
            .into()
        }
    }))
    .into()
}

// display a picklist for picking short labels and associating a value
fn pers_short_picker<'a>(
    pick_choices: &'a [String],
    pick_val: &Option<String>,
    short_val: &str,
    edit: bool,
) -> Element<'a, Message> {
    if !edit {
        return text("").into();
    }
    row![
        pick_list(pick_choices, pick_val.clone(), |instr| {
            Message::PeopleMessages(PeopleMessage::ChooseNewShortLabel(instr))
        })
        .placeholder("Labels"),
        text_input("", short_val)
            .on_input(|instr| Message::PeopleMessages(PeopleMessage::ShortLabelInput(instr)))
            .on_submit(Message::PeopleMessages(PeopleMessage::AddShortLabelVal),)
    ]
    .into()
}

// display a picklist for pick an association label and associating a person
fn pers_assoc_picker<'a>(
    assoc_choices: &[String],
    assoc_pick: &Option<String>,
    pchoices: &'a combo_box::State<PersonIDName>,
    person_choice: &Option<PersonIDName>,
    edit: bool,
) -> Element<'a, Message> {
    if !edit {
        return text("").into();
    }
    let addp = edit && !assoc_pick.is_none() && !person_choice.is_none(); 

    let addbutton = if !addp {
        button("Apply")
    } else {
        button("Apply").on_press(Message::PeopleMessages(PeopleMessage::AddAssoc))
    };

    row![
        pick_list(assoc_choices.to_vec(), assoc_pick.clone(), |instr| {
            Message::PeopleMessages(PeopleMessage::ChooseAssoc(instr))
        })
        .placeholder("Related"),
        combo_box(pchoices, "People", person_choice.as_ref(), |pidn| {
            Message::PeopleMessages(PeopleMessage::AssocTargetPerson(pidn))
        }),
        addbutton,
    ]
    .into()
}

// display a pick list for picking a long label, and a text_editor
// for entering a value
fn pers_content_picker<'a>(
    pick_choices: &'a [String],
    pick_val: &Option<String>,
    long_val: &'a text_editor::Content,

    edit: bool,
) -> Element<'a, Message> {
    if !edit {
        return text("").into();
    }
    row![
        pick_list(pick_choices, pick_val.clone(), |instr| {
            Message::PeopleMessages(PeopleMessage::ChooseNewLongLabel(instr))
        })
        .placeholder("Labels"),
        text_editor(long_val)
            .on_action(|act| Message::PeopleMessages(PeopleMessage::LongLabelInput(act))),
        button("Apply").on_press(Message::PeopleMessages(PeopleMessage::AddLongLabelVal)),
    ]
    .into()
}

// structure for associating a Category with a vactor of lebels,
// each with a list a text_editor Content values
#[derive(Debug, Clone)]
pub struct CatLabeledContent {
    pub cat: String,
    pub labeled_content: Vec<LabeledContent>,
}

// a label and a lsit of text_editor Content values
#[derive(Debug, Clone)]
pub struct LabeledContent {
    pub label: String,
    pub content: Vec<text_editor::Content>,
}
