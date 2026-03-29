use crate::rolodex_model::LabeledStrings;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
// structure to represent a person
pub struct Person {
    // plcaeholder definition
    // for nwo, a simple anme - tbd whether this becomes more complex
    name: String,
    // A Vector of labelled lists of associated people, represented
    // as indices, relative to the same Rolodex as owns this Person.
    assocs: Vec<AssocList>,
    // A Hashmap of labels each with a vector of strings
    annot: HashMap<String, Vec<String>>,
}

impl Person {
    pub fn build(
        name: String,
        assocs: &[AssocList],
        short: &[LabeledStrings],
        long: &[LabeledStrings],
    ) -> Person {
        let mut hm: HashMap<String, Vec<String>> = HashMap::new();

        for ls in short {
            if !hm.contains_key(&ls.label) {
                hm.insert(ls.label.clone(), ls.strings.clone());
            } else {
                let mut v1 = hm.get(&ls.label).unwrap().clone();
                v1.extend(ls.strings.clone());
                hm.insert(ls.label.clone(), v1);
            }
        }
        for ls in long {
            if !hm.contains_key(&ls.label) {
                hm.insert(ls.label.clone(), ls.strings.clone());
            } else {
                let mut v1 = hm.get(&ls.label).unwrap().clone();
                v1.extend(ls.strings.clone());
                hm.insert(ls.label.clone(), v1);
            }
        }
        Person {
            name,
            assocs: assocs.to_vec(),
            annot: hm,
        }
    }

    // Extract the &str name of the person
    pub fn name(&self) -> String {
        self.name.clone()
    }

    // Get an iterator over the Vector of leballed osciation lists
    pub fn assocs_iter(&self) -> impl Iterator<Item = AssocList> {
        self.assocs.clone().into_iter()
    }

    // get the vector of values for a label
    // or Option<None> if not
    pub fn get_annots(&self, cat: &String) -> Option<Vec<String>> {
	self.annot.get(cat).cloned()
    }

    // check if the person annot has a given label
    pub fn check_annot(&self, cat: &String) -> bool {
        self.annot.contains_key(cat)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
// A labelled Vector of Indices
pub struct AssocList {
    pub label: String,      // informational label string for this list
    pub assocs: Vec<usize>, // Vector of ids, all relative to teh same RolodexBase
}

impl AssocList {
    // remove an entry, if present, from an Association List
    pub fn remove_assoc(&mut self, loc: usize) {
        self.assocs = self
            .assocs
            .iter()
            .filter_map(|v| if *v != loc { Some(*v) } else { None })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basec_person() {
        let person = Person::build("PersonTest1".to_string(), &vec![], &vec![], &vec![]);
        let name = person.name();
        assert_eq!(name, "PersonTest1");
    }

    #[test]
    fn assoc_person_test() {
        let person = Person::build(
            "PersonTest2".to_string(),
            &vec![AssocList {
                label: "Parent".to_string(),
                assocs: vec![2],
            }],
            &vec![],
            &vec![],
        );
        assert_eq!(person.name(), "PersonTest2");
        let optassoc = person.assocs_iter().next();
        assert!(optassoc.is_some());
        let assoc = optassoc.unwrap();
        assert_eq!(assoc.label, "Parent");
        assert_eq!(assoc.assocs[0], 2);
    }
}
