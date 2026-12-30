//! UI15 · Yalnızca kurallar saklanır. Eşleşmeler açık sahneden hesaplanır.
use super::rule::Rule;
use super::*;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct SavedRule {
    pub name: String,
    pub rule: Rule,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleRecord {
    schema: u8,
    rules: Vec<SavedRule>,
}

pub(in crate::editor::level) struct Rules {
    pub(super) entries: Vec<SavedRule>,
    pub(super) error: Option<String>,
    file: LocalFile,
}

fn decode(data: &[u8]) -> Result<Vec<SavedRule>, String> {
    let record: RuleRecord = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    let mut names = HashSet::new();
    if record.schema != 1
        || record.rules.iter().any(|entry| {
            !valid_name(&entry.name) || !names.insert(name_key(&entry.name)) || !entry.rule.valid()
        })
    {
        return Err("Geçersiz kural kaydı / Invalid selection rules file".into());
    }
    Ok(record.rules)
}

impl Rules {
    pub fn open(source: &Source, v: &Version) -> Self {
        let file = LocalFile::open(
            &source.root,
            &source.project_id,
            &source.key,
            "selection-rules-v1",
        );
        Self::load(file, v)
    }

    fn load(file: LocalFile, v: &Version) -> Self {
        let (entries, error) = match file.data().and_then(|data| data.map_or(Ok(vec![]), decode)) {
            Ok(entries) => (entries, None),
            Err(e) => (vec![], Some(e)),
        };
        // Silinen bir üst nesnenin kimliği yeni bir dala verilmemeli.
        v.serials
            .borrow_mut()
            .existing
            .extend(entries.iter().filter_map(|e| e.rule.parent.clone()));
        Self {
            entries,
            error,
            file,
        }
    }

    pub(super) fn save(
        &mut self,
        i: Option<usize>,
        name: &str,
        rule: &Rule,
        lang: Lang,
    ) -> Result<(), String> {
        let name = name.trim();
        if !valid_name(name) {
            return Err(lang
                .t(
                    "1–64 karakterlik bir ad yaz",
                    "Enter a name with 1–64 characters",
                )
                .into());
        }
        let key = name_key(name);
        if self
            .entries
            .iter()
            .enumerate()
            .any(|(index, entry)| Some(index) != i && name_key(&entry.name) == key)
        {
            return Err(lang.t("Bu ad kullanımda", "Name already in use").into());
        }
        if !rule.valid() {
            return Err(lang
                .t("Geçersiz seçim kuralı", "Invalid selection rule")
                .into());
        }
        let mut rules = self.entries.clone();
        let entry = SavedRule {
            name: name.to_owned(),
            rule: rule.clone(),
        };
        if let Some(index) = i {
            *rules
                .get_mut(index)
                .ok_or(lang.t("Kural bulunamadı", "Rule not found"))? = entry;
        } else {
            rules.push(entry);
        }
        self.persist(rules)
    }

    pub(super) fn delete(&mut self, i: usize) -> Result<(), String> {
        if i >= self.entries.len() {
            return Err("Kural bulunamadı / Rule not found".into());
        }
        let mut rules = self.entries.clone();
        rules.remove(i);
        self.persist(rules)
    }

    fn persist(&mut self, rules: Vec<SavedRule>) -> Result<(), String> {
        // Okuma hatası kalıcıdır. Yazma hatasında aynı işlem tekrar denenebilir.
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        let record = RuleRecord { schema: 1, rules };
        let bytes = if record.rules.is_empty() {
            None
        } else {
            Some(serde_json::to_vec(&record).map_err(|e| e.to_string())?)
        };
        self.file.write(bytes)?;
        self.entries = record.rules;
        Ok(())
    }
}
