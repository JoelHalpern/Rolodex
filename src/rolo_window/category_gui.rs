use crate::rolo_window::{col_of_iterstring, Message, RoloGuiState};
use iced::widget::{column, pick_list, row, rule, text, text_input};
use iced::widget::Column;
use iced::Length;

#[derive(Debug, Clone)]
pub enum CategoryType {
    Short,
    Long,
    Assoc,
    Subsidiary,
}

// the set of messages for manipulating category / label configuration
#[derive(Debug, Clone)]
pub enum CategoryMessage {
    DelCategoryPressed(CategoryType, String),
    AddCategoryTyped(CategoryType, String),
    AddCategoryEntry(CategoryType),
    CategoryPick(String),
}

// the iced gui state when manipualting category / label configuration
#[derive(Debug, Clone)]
pub struct CategoryState {
    short_entry: String,
    long_entry: String,
    assoc_entry: String,
    subcat_selectopt: Option<String>,
    subcat_selection: String,
    subcat_entry: String,
}

impl CategoryState {
    pub fn new() -> CategoryState {
        CategoryState {
            short_entry: "".to_string(),
            long_entry: "".to_string(),
            assoc_entry: "".to_string(),
            subcat_selectopt: None,
            subcat_selection: "".to_string(),
            subcat_entry: "".to_string(),
        }
    }

    // clean up the category gui state
    pub fn clean(&mut self) {
        self.short_entry = "".to_string();
        self.long_entry = "".to_string();
        self.assoc_entry = "".to_string();
        self.subcat_selectopt = None;
        self.subcat_selection = "".to_string();
        self.subcat_entry = "".to_string();
    }
}

// process the iced messages related to manipualting category / label configuration
pub fn category_update(
    guistate: &mut RoloGuiState,
    message: CategoryMessage,
) -> iced::Task<Message> {
    match message {
        CategoryMessage::DelCategoryPressed(cat, instr) => {
            if let Some(dex) = &mut guistate.rolodex {
                guistate.database_dirty = true;
                match cat {
                    CategoryType::Short => dex.del_short_cat(instr),
                    CategoryType::Long => dex.del_long_cat(instr),
                    CategoryType::Assoc => dex.del_assoc_label(instr),
                    CategoryType::Subsidiary => {
                        if !guistate.category.subcat_selection.is_empty() {
                            dex.del_cat_label(guistate.category.subcat_selection.clone(), instr);
                        }
                    }
                }
            }
        }
        CategoryMessage::AddCategoryTyped(cat, instr) => match cat {
            CategoryType::Short => guistate.category.short_entry = instr.trim().to_string(),
            CategoryType::Long => guistate.category.long_entry = instr.trim().to_string(),
            CategoryType::Assoc => guistate.category.assoc_entry = instr.trim().to_string(),
            CategoryType::Subsidiary => guistate.category.subcat_entry = instr.trim().to_string(),
        },
        CategoryMessage::AddCategoryEntry(cat) => {
            if let Some(dex) = &mut guistate.rolodex {
                guistate.database_dirty = true;
                match cat {
                    CategoryType::Short => {
                        let s = guistate.category.short_entry.clone();
                        guistate.category.short_entry = "".to_string();
                        dex.add_short_cat(s);
                    }
                    CategoryType::Long => {
                        dex.add_long_cat(guistate.category.long_entry.clone());
                        guistate.category.long_entry = "".to_string();
                    }
                    CategoryType::Assoc => {
                        dex.add_assoc_label(guistate.category.assoc_entry.clone());
                        guistate.category.assoc_entry = "".to_string();
                    }
                    CategoryType::Subsidiary => {
                        if !guistate.category.subcat_selection.is_empty() {
                            dex.add_cat_label(
                                guistate.category.subcat_selection.clone(),
                                guistate.category.subcat_entry.clone(),
                            );
                        }
                        guistate.category.subcat_entry = "".to_string();
                    }
                }
            }
        }
        CategoryMessage::CategoryPick(instr) => {
            guistate.category.subcat_selection = instr.clone();
            guistate.category.subcat_selectopt = Some(instr.clone())
        }
    };
    iced::Task::none()
}

// display information about the category / label configuration
pub fn category_panel(guistate: &RoloGuiState) -> Column<'_, Message> {
    let rolo = &guistate.rolodex.as_ref().unwrap();
    let subcats: Vec<_> = rolo.cat_keys();
    let subcat = guistate.category.subcat_selection.clone();
    let subiter = if !subcat.is_empty() {
        col_of_iterstring(rolo.cat_label_iter(subcat), |instr| {
            Message::CategoryMessages(CategoryMessage::DelCategoryPressed(
                CategoryType::Subsidiary,
                instr,
            ))
        })
    } else {
        column![].into()
    };

    column!(
        text("Short Categories:"),
        rule::horizontal(1),
        col_of_iterstring(rolo.short_cat_iter(), |instr| {
            Message::CategoryMessages(CategoryMessage::DelCategoryPressed(
                CategoryType::Short,
                instr,
            ))
        }),
        rule::horizontal(1),
        row![
            text("new: "),
            text_input("", &guistate.category.short_entry)
                .on_submit(Message::CategoryMessages(
                    CategoryMessage::AddCategoryEntry(CategoryType::Short)
                ))
                .on_input(
                    |instr| Message::CategoryMessages(CategoryMessage::AddCategoryTyped(
                        CategoryType::Short,
                        instr
                    ))
                )
                .width(Length::Fill)
        ],
        rule::horizontal(1),
        text("Long Categories"),
        col_of_iterstring(rolo.long_cat_iter(), |instr| {
            Message::CategoryMessages(CategoryMessage::DelCategoryPressed(
                CategoryType::Long,
                instr,
            ))
        }),
        row![
            text("new: "),
            text_input("", &guistate.category.long_entry)
                .on_submit(Message::CategoryMessages(
                    CategoryMessage::AddCategoryEntry(CategoryType::Long)
                ))
                .on_input(
                    |instr| Message::CategoryMessages(CategoryMessage::AddCategoryTyped(
                        CategoryType::Long,
                        instr
                    ))
                )
                .width(Length::Fill)
        ],
        rule::horizontal(1),
        text("Association Labels"),
        col_of_iterstring(rolo.assoc_labels_iter(), |instr| {
            Message::CategoryMessages(CategoryMessage::DelCategoryPressed(
                CategoryType::Assoc,
                instr,
            ))
        }),
        row![
            text("new: "),
            text_input("", &guistate.category.assoc_entry)
                .on_submit(Message::CategoryMessages(
                    CategoryMessage::AddCategoryEntry(CategoryType::Assoc)
                ))
                .on_input(
                    |instr| Message::CategoryMessages(CategoryMessage::AddCategoryTyped(
                        CategoryType::Assoc,
                        instr
                    ))
                )
                .width(Length::Fill)
        ],
        rule::horizontal(1),
        pick_list(subcats, guistate.category.subcat_selectopt.clone(), |instr| {
            Message::CategoryMessages(CategoryMessage::CategoryPick(instr))
        })
        .placeholder("Select a Subcategory"),
        subiter,
        row![
            text("new: "),
            text_input("", &guistate.category.subcat_entry)
                .on_submit(Message::CategoryMessages(
                    CategoryMessage::AddCategoryEntry(CategoryType::Subsidiary)
                ))
                .on_input(
                    |instr| Message::CategoryMessages(CategoryMessage::AddCategoryTyped(
                        CategoryType::Subsidiary,
                        instr
                    ))
                )
                .width(Length::Fill)
        ],
    )
}
