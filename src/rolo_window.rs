use crate::rolodex_model::RolodexBase;
use iced::widget::{button, column, container, row, scrollable, text};
use iced::widget::{Column, Row};
use iced::{Element, Length, Task};
use std::fs;
use std::fs::File;

mod category_gui;
mod people_gui;
mod person_gui;

pub fn rologui_base() -> iced::Result {
    iced::application(RoloGuiState::new, RoloGuiState::update, RoloGuiState::view)
        .title("Rolodex")
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    NewRolodex,
    LoadRolodex,
    LoadFileSelected(rfd::FileHandle),
    FileRead(String),
    FileCancelled,
    SaveRolodex,
    SaveFileSelected(rfd::FileHandle),
    Categories,
    CategoryMessages(category_gui::CategoryMessage),
    PeopleMessages(people_gui::PeopleMessage),
    PersonMessages(person_gui::PersonMessage),
    DiscardAll,
}

// the root of the iced gui state for this program
pub struct RoloGuiState {
    rolodex: Option<RolodexBase>,
    main_state: MainPanelGuiState,
    category: category_gui::CategoryState,
    people: people_gui::PeopleGuiState,
    database_dirty: bool,
    mainpanel_dirty: bool,
    file_name: String,
    messageline: Result<String, String>,
    alt_control: bool,
}

impl Default for RoloGuiState {
    fn default() -> Self {
        RoloGuiState {
            rolodex: None,
            main_state: MainPanelGuiState::default(),
            category: category_gui::CategoryState::new(),
            people: people_gui::PeopleGuiState::default(),
            database_dirty: false,
            mainpanel_dirty: false,
            file_name: "".to_string(),
            messageline: Ok("".to_string()),
            alt_control: false,
        }
    }
}

impl Clone for RoloGuiState {
    fn clone(&self) -> RoloGuiState {
        RoloGuiState {
            rolodex: self.rolodex.clone(),
            main_state: self.main_state.clone(),
            category: self.category.clone(),
            people: self.people.clone(),
            database_dirty: self.database_dirty,
            mainpanel_dirty: self.mainpanel_dirty,
            file_name: self.file_name.clone(),
            messageline: self.messageline.clone(),
            alt_control: self.alt_control,
        }
    }
}

impl RoloGuiState {
    fn new() -> Self {
        RoloGuiState::default()
    }

    fn update(&mut self, message: Message) -> iced::Task<Message> {
        self.messageline = Ok("".to_string());
        match message {
            Message::DiscardAll => {
                if !self.alt_control {
                    self.rolodex = Some(RolodexBase::new("DmmyName for now".to_owned()));
                    self.main_state.panel_state = MainPanelEnum::Empty;
                    self.category.clean();
                    self.people.clean();
                    self.database_dirty = false;
                    self.mainpanel_dirty = false;
		    self.main_state.panel_state = MainPanelEnum::People;
                }
            }
            Message::NewRolodex => {
                if !self.alt_control {
                    self.rolodex = Some(RolodexBase::new("DummyName For now".to_owned()));
                    self.main_state.panel_state = MainPanelEnum::Empty;
                    self.category.clean();
                    self.people.clean();
                    self.database_dirty = false;
                    self.mainpanel_dirty = false;
		    self.main_state.panel_state = MainPanelEnum::People;
                }
            }
            Message::FileCancelled => {
                self.alt_control = false;
                self.messageline = Ok("File Cancelled".to_string());
            }
            Message::LoadRolodex => {
                if !self.alt_control {
                    self.alt_control = true;
                    self.messageline = Ok("Selecting and Reading File".to_string());
                    return select_load_file();
                }
            }
            Message::LoadFileSelected(handle) => {
                self.file_name = handle.file_name().clone();
                return Task::perform(do_read_file(handle), Message::FileRead);
            }
            Message::FileRead(content) => {
                if content.is_empty() {
                    self.messageline = Ok("File Load cancelled.".to_string());
                    self.alt_control = false;
                } else {
                    let fr = serde_json::from_str(&content);
                    match fr {
                        Ok(dex) => {
                            self.rolodex = Some(dex);
                            self.messageline = Ok("File Loaded".to_string());
                        }
                        Err(_) => {
                            self.messageline = Err("Error reading JSON file.".to_string());
                            self.rolodex = None;
                        }
                    }
                    self.alt_control = false;
                }
            }
            Message::SaveRolodex => {
                if !self.alt_control {
                    self.alt_control = true;
                    self.messageline = Ok("Selecting and Saving Rolodex".to_string());
                    return select_save_file(self.file_name.clone());
                }
            }
            Message::SaveFileSelected(handle) => {
                let filep = handle.path();
                let mut bfp = filep.to_path_buf();
                bfp.push(".bak");
                let bfpp = bfp.as_path();
                if filep.exists() {
                    self.messageline = Ok("Renaming existing file".to_string());
                    if fs::rename(filep, bfpp).is_err() {
                        self.messageline = Err("Error Renaming file".to_string());
                    };
                }
                let file_result = File::create(filep);
                match file_result {
                    Ok(f) => {
                        self.rolodex.as_mut().unwrap().set_name(&handle.file_name());
                        let _ = serde_json::to_writer(f, self.rolodex.as_ref().unwrap());
                        self.database_dirty = false;
                        self.messageline = Ok("Saved rolodex".to_string());
                    }
                    Err(_) => self.messageline = Err("Error creating save file.".to_string()),
                }
                self.alt_control = false;
                self.main_state.panel_state = MainPanelEnum::People;
            }
            Message::Categories => self.main_state.panel_state = MainPanelEnum::Categories,
            Message::CategoryMessages(mess) => {
                return category_gui::category_update(self, mess);
            }
            Message::PeopleMessages(mess) => {
                return people_gui::people_update(self, mess);
            }
            Message::PersonMessages(mess) => {
                return person_gui::person_update(self, mess);
            }
        }
        iced::Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let msgtext = match &self.messageline {
            Ok(line) => text(line.clone()),
            Err(line) => text(line.clone()).style(text::warning),
        };
        container(column![
            self.top_panel().width(Length::Fill),
            msgtext,
            scrollable(self.rolo_main_panel().width(Length::Fill)).spacing(2),
        ])
        .into()
    }

    // display the top row with the rolodex name and buttons
    fn top_panel(&self) -> Row<'_, Message> {
        let mut rname = "".to_string();
        let mut b1 = button("New");
        let mut b2 = button("Load");
        let mut b3 = button("Save");
        let mut b4 = button("Category");
        let mut b5 = button("People");
        let mut b6 = button("Discard All");

        match &self.rolodex {
            None => {
                b1 = b1.on_press(Message::NewRolodex);
                b2 = b2.on_press(Message::LoadRolodex);
            }

            Some(dex) => {
                rname = dex.name().clone();
                if !self.alt_control && !self.database_dirty {
                    b1 = b1.on_press(Message::NewRolodex);
                }
                if !self.alt_control && !self.database_dirty {
                    b2 = b2.on_press(Message::LoadRolodex)
                };
                if !self.alt_control && !self.mainpanel_dirty && self.database_dirty {
                    b3 = b3.on_press(Message::SaveRolodex)
                };
                if !self.alt_control && !self.mainpanel_dirty {
                    b4 = b4.on_press(Message::Categories)
                };
                if !self.alt_control && !self.mainpanel_dirty {
                    b5 = b5.on_press(Message::PeopleMessages(
                        people_gui::PeopleMessage::PeopleButtonPressed,
                    ))
                }
                if !self.alt_control {
                    b6 = b6.on_press(Message::DiscardAll);
                }
            }
        }

        row![text("Rolodex:"), text(rname), b1, b2, b3, b4, b5, b6,].spacing(4)
    }

    // dispatch to the various possible main panel display routines
    fn rolo_main_panel(&self) -> Column<'_, Message> {
        if self.alt_control {
            // display nothing if async file operations are running
            column![]
        } else {
            match self.main_state.panel_state {
                MainPanelEnum::Empty => column![],
                MainPanelEnum::Categories => category_gui::category_panel(self),
                MainPanelEnum::People => people_gui::people_list_panel(self),
                MainPanelEnum::Person => person_gui::person_panel(self),
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum MainPanelEnum {
    Empty,
    Categories,
    People,
    Person,
}

#[derive(Debug)]
struct MainPanelGuiState {
    panel_state: MainPanelEnum,
}

impl Default for MainPanelGuiState {
    fn default() -> Self {
        MainPanelGuiState {
            panel_state: MainPanelEnum::Empty,
        }
    }
}

impl Clone for MainPanelGuiState {
    fn clone(&self) -> MainPanelGuiState {
        MainPanelGuiState {
            panel_state: match &self.panel_state {
                MainPanelEnum::Empty => MainPanelEnum::Empty,
                MainPanelEnum::Categories => MainPanelEnum::Categories,
                MainPanelEnum::People => MainPanelEnum::People,
                MainPanelEnum::Person => MainPanelEnum::Person,
            },
        }
    }
}

// turn an iterator of strings into a column of rows,
// each with the string and a delete button to call the specified function
fn col_of_iterstring<'a>(
    instrings: impl IntoIterator<Item = &'a String>,
    on_delete: impl Fn(String) -> Message,
) -> Element<'a, Message> {
    column(instrings.into_iter().map(move |item| {
        row![
            text(item.clone()).width(Length::FillPortion(9)),
            button("Del")
                .style(button::danger)
                .on_press(on_delete(item.clone()))
                .width(Length::FillPortion(1)),
        ]
        .into()
    }))
    .into()
}

// invoke an rfd file selection async dialog for a file to load,
// and send back a suitable message to the iced dispatcher
fn select_load_file() -> Task<Message> {
    Task::future(
        rfd::AsyncFileDialog::new()
            .set_title("Open a Rolodex")
            .add_filter("json", &["json"])
            .pick_file(),
    )
    .then(|handle| match handle {
        // The user has cancelled the operation, so we return a "Cancelled" message.
        None => Task::done(Message::FileCancelled),
        Some(file_handle) => Task::done(Message::LoadFileSelected(file_handle)),
    })
}

// invoke an rfd file selector async dialog for a faile to save into,
// and send back a suitable message to the iced dispatcher
fn select_save_file(fname: String) -> Task<Message> {
    Task::future(
        rfd::AsyncFileDialog::new()
            .set_file_name(fname)
            .add_filter("json", &["json"])
            .save_file(),
    )
    .then(|handle| match handle {
        Some(handle) => Task::done(Message::SaveFileSelected(handle)),
        None => Task::done(Message::FileCancelled),
    })
}

// perform the asynchronous read of the file.
async fn do_read_file(handle: rfd::FileHandle) -> String {
    let content = handle.read().await;
    String::from_utf8(content).expect("Error converting dataa from file.")
}
