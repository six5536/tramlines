//! The texts that the rules of a schema took in its complete examples,
//! which a finding on a text that fails its rule shows as the rule's
//! example (`TL_150`).

use std::{borrow::Borrow, collections::BTreeMap};

use super::States;

// sokf:begin taken
/// The text that each rule of one kind took in the complete examples of a
/// schema, by the key that names the rule, such as a frontmatter key: for
/// each rule, one text from each example that shows it, with the states of
/// the example, in the order of the combinations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken<K> {
    texts: BTreeMap<K, Vec<(States, String)>>,
}
// sokf:end taken

impl<K> Default for Taken<K> {
    fn default() -> Self {
        Taken {
            texts: BTreeMap::new(),
        }
    }
}

impl<K: Ord> Taken<K> {
    /// Keep `text` as the text that the rule `key` took in the example at
    /// `states`, after the texts of the examples kept before it. The first
    /// text of one example for a rule stands for the example, so a later
    /// text of the same example is not kept.
    pub fn add(&mut self, key: K, states: &States, text: String) {
        let texts = self.texts.entry(key).or_default();
        if texts.iter().all(|(s, _)| s != states) {
            texts.push((states.clone(), text));
        }
    }

    /// The text that a finding on a document at `states` shows for the rule
    /// `key`: the text of the example at those states, else of the first
    /// example that the rule took a text in, and `None` where no example
    /// shows the rule.
    // sokf-implements: TL_150
    pub fn at<Q>(&self, key: &Q, states: &States) -> Option<&str>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let texts = self.texts.get(key)?;
        texts
            .iter()
            .find(|(s, _)| s == states)
            .or_else(|| texts.first())
            .map(|(_, text)| text.as_str())
    }

    /// Every text that the rule `key` took, one for each example that shows
    /// it, in the order of the combinations.
    pub fn all<Q>(&self, key: &Q) -> impl Iterator<Item = &str>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.texts
            .get(key)
            .into_iter()
            .flatten()
            .map(|(_, text)| text.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(state: &str) -> States {
        States(BTreeMap::from([(
            "state".to_string(),
            vec![state.to_string()],
        )]))
    }

    // The text of the example at the document's states wins, else the
    // first example's, and a rule that no example shows has none.
    #[test]
    fn the_text_at_the_states_else_the_first() {
        let mut taken = Taken::default();
        taken.add("title", &at("open"), "Fix the cache".to_string());
        taken.add("title", &at("closed"), "Add the cache".to_string());
        taken.add("title", &at("closed"), "A second title".to_string());
        assert_eq!(taken.at("title", &at("closed")), Some("Add the cache"));
        assert_eq!(taken.at("title", &at("later")), Some("Fix the cache"));
        assert_eq!(taken.at("tags", &at("open")), None);
        assert_eq!(
            taken.all("title").collect::<Vec<_>>(),
            vec!["Fix the cache", "Add the cache"]
        );
    }
}
