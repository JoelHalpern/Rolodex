use crate::rolo_window::{MainPanelEnum, Message, RoloGuiState};
use crate::rolodex_model::RolodexBase;
use crate::rolo_window::person_gui;
use iced::widget::Column;
use iced::widget::{
    button, column, row, scrollable, text, text_input,
};
use std::collections::HashMap;
use crate::rolo_window::person_gui::PersonDataHolder;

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
}

// the people aprt of the iced gui state
#[derive(Debug, Clone)]
pub struct PeopleGuiState {
    search: String,
    archives: bool,
    pub short_label_list: Vec<String>,
    pub long_label_list: Vec<String>,
    pub label_to_cat: HashMap<String, String>,
    pub person: PersonDataHolder,
}

impl Default for PeopleGuiState {
    fn default() -> Self {
        PeopleGuiState {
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

// the update handler for the people screen
pub fn people_update(guistate: &mut RoloGuiState, message: PeopleMessage) -> iced::Task<Message> {
    match message {
        PeopleMessage::PeopleButtonPressed => {
            guistate.main_state.panel_state = MainPanelEnum::People;
            guistate.people.person.clean();
            if let Some(rolo) = &guistate.rolodex {
                guistate.people.mk_indices(rolo);
            } else {
                guistate.people.label_to_cat = HashMap::new();
            }
        }
        PeopleMessage::UseActivePeople => guistate.people.archives = false,
        PeopleMessage::UseArchivePeople => guistate.people.archives = true,
        PeopleMessage::AddPerson => person_gui::PersonDataHolder::empty_person(guistate),
        PeopleMessage::ViewPerson(id) => {
	    guistate.main_state.panel_state = MainPanelEnum::Person;
            guistate.people.person =
                PersonDataHolder::from_person(guistate.rolodex.as_ref().unwrap(), id, false);
        }
        PeopleMessage::EditPerson(id) => {
	    guistate.main_state.panel_state = MainPanelEnum::Person;	    
            guistate.people.person =
                PersonDataHolder::from_person(guistate.rolodex.as_ref().unwrap(), id, true);
        }
        PeopleMessage::DelPerson(id) => {
            if let Some(dex) = &mut guistate.rolodex {
                if dex.check_noref(id) {
                    guistate.database_dirty = true;
                    (*dex).remove_person_entry(id);
                } else {
                    guistate.messageline =
                        Err("Still references to person you attempted to delete".to_string());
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
    }
    iced::Task::none()
}

// display a list of all the people (either just active or just archvied),
// with a filter search box applied
pub fn people_list_panel<'a>(guistate: &RoloGuiState) -> Column<'a, Message> {
    let rolo = &guistate.rolodex.as_ref().unwrap();
    let pstate = &guistate.people;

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
