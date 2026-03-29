use crate::person_model::Person;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
// Base structure (object) for the rolodex.
// This owns all people (and, once implemented, organizations)
// it also holds various lists of labels used in people, etc.
pub struct RolodexBase {
    // if non-empty, the name of the file used to build the rolodex
    name: String,
    // All the people stored in the rolodex
    max_person_id: usize,
    people: HashMap<usize, Person>,
    archivedpeople: HashMap<usize, Person>,
    // categories of relatively short string annotations
    shortcategories: Vec<String>,
    // categories of relatively long string annotations
    longcategories: Vec<String>,
    // labels usable with each category
    categorylabels: HashMap<String, Vec<String>>,
    // labels for use with associations between people
    assoclabels: Vec<String>,
}

impl RolodexBase {
    // extract the name of the rolodex
    // once file loading / storing is implemented, this will be
    // the filename persisting the data
    pub fn name(&self) -> String {
        self.name.clone()
    }

    // change the name associated with a rolodex
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_owned();
    }

    // construct a rolodexrolo_
    // when file loading is implemented, if a filename is provided it will
    // load the rolodex data from teh file.  If name is "", then it will
    // construct an empty rolodex with sensible defaults
    pub fn new(name: String) -> RolodexBase {
        let mut hm = HashMap::new();
        hm.insert(
            "Dates".to_owned(),
            ["Birthdate", "Anniversary", "Death date", "HebrewDeath date"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        hm.insert("Nicknames".to_owned(), vec!["usual nickname".to_owned()]);
        hm.insert(
            "Phone".to_owned(),
            ["home phone", "cell phone", "office phone"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        hm.insert(
            "Email".to_owned(),
            ["personal email", "backup email", "work email"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        hm.insert(
            "Notes".to_owned(),
            ["Sizes", "Miscellaneous Notes"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        hm.insert(
            "Addresses".to_owned(),
            ["home address", "mailing address", "work address"]
                .into_iter()
                .map(String::from)
                .collect(),
        );

        RolodexBase {
            name,
            max_person_id: 0,
            people: HashMap::new(),
            archivedpeople: HashMap::new(),
            shortcategories: ["Dates", "Nicknames", "Phone", "Email"]
                .into_iter()
                .map(String::from)
                .collect(),
            longcategories: ["Notes", "Addresses"]
                .into_iter()
                .map(String::from)
                .collect(),
            assoclabels: ["Friends", "Parents", "Children", "Organizations"]
                .into_iter()
                .map(String::from)
                .collect(),
            categorylabels: hm,
        }
    }

    // check that there are no references from other people to the selected one
    pub fn check_noref(&self, chkid: usize) -> bool {
        for (id, per) in self.people.iter() {
            if *id != chkid {
                for assoc in per.assocs_iter() {
                    for aid in assoc.assocs {
                        if aid == chkid {
                            return false;
                        }
                    }
                }
            }
        }
        for (id, per) in self.archivedpeople.iter() {
            if *id != chkid {
                for assoc in per.assocs_iter() {
                    for aid in assoc.assocs {
                        if aid == chkid {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    // remove a Person at the given id from teh person HashMap
    pub fn remove_person_entry(&mut self, id: usize) {
        if self.people.contains_key(&id) {
            self.people.remove(&id);
        }
    }

    // add a Person into the person Vec.
    // Makes sure that the person is not already present
    //  Otherwise, updates the person with the correct back-pointer to
    // their own entry, and then stores the person reference in the Vector
    pub fn add_person(&mut self, person: Person) -> usize {
        let mut nextid = self.max_person_id;
        nextid += 1;
        self.max_person_id = nextid;
        self.people.insert(nextid, person);
        nextid
    }

    // return the person reference at the given location reference
    // checks that the location reference points to the rolodex on which
    // it is being called, panics for various internal inconsistencies
    // in the rolodex structure.
    // Then makes extracts the person reference.
    pub fn get_person(&self, id: usize) -> Option<&Person> {
        let op1 = self.people.get(&id);
        match op1 {
            Some(_) => op1,
            None => {
                let op2 = self.archivedpeople.get(&id);
                match op2 {
                    Some(_) => op2,
                    None => None,
                }
            }
        }
    }

    // replace the persosn at a give id
    pub fn replace_person(&mut self, id: usize, person: Person) {
        self.people.insert(id, person);
    }

    // move a person from the active set to the archived set
    pub fn archive_person(&mut self, id: usize) {
        if let Some(p) = self.people.get(&id) {
            let lp = p.clone();
            self.people.remove(&id);
            self.archivedpeople.insert(id, lp);
        }
    }

    // move a person from the archive set to the active set
    pub fn unarchive_person(&mut self, id: usize) {
        if let Some(p) = self.archivedpeople.get(&id) {
            let lp = p.clone();
            self.archivedpeople.remove(&id);
            self.people.insert(id, lp);
        }
    }

    // provide a sorted list of (id, people name) pairs subject to a filter string
    pub fn filtersort_peoplenames_withid(&self, filter: &String) -> Vec<PersonIDName> {
        let mut pnv = self
            .people
            .iter()
            .filter(|(_id, person)| {
                filter.is_empty() || !person.name().matches(filter).collect::<Vec<_>>().is_empty()
            })
            .map(|(id, person)| PersonIDName {
                id: *id,
                name: person.name(),
            })
            .collect::<Vec<_>>();
        pnv.sort_by(|pnid1, pnid2| pnid1.name.cmp(&pnid2.name));
        pnv
    }

    // provide a sorted list of (id, people names pairs subject to a filter string,
    // using archvied people instead of active people
    pub fn filtersort_archivednames_withid(&self, filter: &String) -> Vec<PersonIDName> {
        let mut pnv = self
            .archivedpeople
            .iter()
            .filter(|(_id, person)| {
                filter.is_empty() || !person.name().matches(filter).collect::<Vec<_>>().is_empty()
            })
            .map(|(id, person)| PersonIDName {
                id: *id,
                name: person.name(),
            })
            .collect::<Vec<_>>();
        pnv.sort_by(|pnid1, pnid2| pnid1.name.cmp(&pnid2.name));
        pnv
    }

    // Return an iterator over the short categories
    pub fn short_cat_iter(&self) -> impl Iterator<Item = &String> {
        self.shortcategories.iter()
    }

    // add a short category string, and create an empty set of sub-labels
    pub fn add_short_cat(&mut self, name: String) {
        if !name.is_empty()
            && !self.shortcategories.contains(&name)
            && !self.categorylabels.contains_key(&name)
        {
            self.shortcategories.push(name.clone());
            self.categorylabels.insert(name.clone(), vec![]);
        }
    }

    // delete s short category name, and all its sub-labels
    pub fn del_short_cat(&mut self, name: String) {
        let mut found = false;
        let mut index = 0;
        for val in self.shortcategories.iter() {
            if *val == name {
                found = true;
            } else if !found {
                index += 1;
            }
        }
        if found {
            self.shortcategories.remove(index);
            if self.categorylabels.contains_key(&name) {
                self.categorylabels.remove(&name);
            }
        }
    }

    // return an iterator over the long categories
    pub fn long_cat_iter(&self) -> impl Iterator<Item = &String> {
        self.longcategories.iter()
    }

    // add a long category string, and create an empty set of sub-labels
    pub fn add_long_cat(&mut self, name: String) {
        if !name.is_empty()
            && !self.longcategories.contains(&name)
            && !self.categorylabels.contains_key(&name)
        {
            self.longcategories.push(name.clone());
            self.categorylabels.insert(name.clone(), vec![]);
        }
    }

    // delete a long category name, and all its sub-labels
    pub fn del_long_cat(&mut self, name: String) {
        let mut found = false;
        let mut index = 0;
        for val in self.longcategories.iter() {
            if *val == name {
                found = true;
            } else if !found {
                index += 1;
            }
        }
        if found {
            self.longcategories.remove(index);
            if self.categorylabels.contains_key(&name) {
                self.categorylabels.remove(&name);
            }
        }
    }

    // add a label within a category
    // If the category is not properly defined, do nothing
    pub fn add_cat_label(&mut self, cat: String, name: String) {
        if !name.is_empty() {
            if let Some(v) = self.categorylabels.get_mut(&cat) {
                if !v.contains(&name) {
                    v.push(name);
                }
            }
        }
    }

    // delete a label within a category
    // if the category is not properly defined, do nothing
    pub fn del_cat_label(&mut self, cat: String, name: String) {
        if let Some(v) = self.categorylabels.get(&cat) {
            let newv = v
                .iter()
                .filter_map(|v| if *v != name { Some((*v).clone()) } else { None })
                .collect();
            self.categorylabels.insert(cat, newv);
        }
    }

    // get an iterator over the category names in the HashMap
    pub fn cat_keys(&self) -> Vec<String> {
        let mut kvec: Vec<_> = vec![];
        for keyval in self.categorylabels.keys() {
            kvec.push(keyval.clone());
        }
        kvec
    }

    // get an iterator over the labels for a specific category
    // the category must be defined, even if the values vactor is empty
    pub fn cat_label_iter(&self, cat: String) -> impl Iterator<Item = &String> {
        if let Some(strvals) = self.categorylabels.get(&cat) {
            strvals.iter()
        } else {
            // Called cat_label_iter without making sure the cat existed
            panic!("Extracting Label iterator without proper category.");
        }
    }

    // add sn association label
    pub fn add_assoc_label(&mut self, name: String) {
        if !name.is_empty() && !self.assoclabels.contains(&name) {
            self.assoclabels.push(name);
        }
    }

    // delete an association label
    pub fn del_assoc_label(&mut self, name: String) {
        let mut found = false;
        let mut index = 0;
        for val in self.assoclabels.iter() {
            if *val == name {
                found = true;
            } else if !found {
                index += 1;
            }
        }
        if found {
            self.assoclabels.remove(index);
        }
    }

    // get an iterator over the association labels
    pub fn assoc_labels_iter(&self) -> impl Iterator<Item = &String> {
        self.assoclabels.iter()
    }

    // get a copy of the available association labels in a vector
    pub fn assoc_label_list(&self) -> &[String] {
        &self.assoclabels
    }
}

// A structure to pare a label with a list of strings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LabeledStrings {
    pub label: String,
    pub strings: Vec<String>,
}

// a structure to reprent the paring of a person's id and the person's name
#[derive(Debug, Clone)]
pub struct PersonIDName {
    pub id: usize,
    pub name: String,
}

// a fromater for the PersonIDName that formats just the name part so
// that a combo_box can use it for selection
impl std::fmt::Display for PersonIDName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::person_model::{Person, AssocList};

    #[test]
    fn basic_rolodex() {
        let mut rolo = RolodexBase::new("TestName".to_string());
        let name = rolo.name();
        assert_eq!(name, "TestName");
        rolo.set_name(&"TestName2".to_string());
        let name2 = rolo.name();
        assert_eq!(name2, "TestName2");
    }

    #[test]
    fn rolo_person_test() {
        let mut rolo = RolodexBase::new("TestName3".to_string());
        let per1 = Person::build("Person1".to_string(), &vec![], &vec![], &vec![]);
        let p1id = rolo.add_person(per1);
        let per2 = Person::build(
            "Person2".to_string(),
            &vec![AssocList {
                label: "Parent".to_string(),
                assocs: vec![p1id],
            }],
            &vec![],
            &vec![],
        );
        let p2id = rolo.add_person(per2);
        assert_eq!(rolo.check_noref(p1id), false);
        let optper = rolo.get_person(p1id);
        assert!(optper.is_some());
        rolo.remove_person_entry(p2id);
        assert!(rolo.check_noref(p1id));
	assert_eq!(rolo.filtersort_peoplenames_withid(&"".to_string()).len(), 1);
	assert_eq!(rolo.filtersort_archivednames_withid(&"".to_string()).len(), 0);
	rolo.archive_person(p1id);
	assert_eq!(rolo.filtersort_peoplenames_withid(&"".to_string()).len(), 0);
	assert_eq!(rolo.filtersort_archivednames_withid(&"".to_string()).len(), 1);
	rolo.unarchive_person(p1id);
	assert_eq!(rolo.filtersort_peoplenames_withid(&"".to_string()).len(), 1);
	assert_eq!(rolo.filtersort_archivednames_withid(&"".to_string()).len(), 0);
    }
}
