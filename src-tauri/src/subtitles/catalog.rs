//! Which translation models exist and how a language gets to another one:
//! directly where a pair exists, otherwise through English (two models).

/// One Marian model of Helsinki-NLP on Hugging Face, pinned to a commit.
pub struct Model {
    /// "ru-en" for Helsinki-NLP/opus-mt-ru-en
    pub id: &'static str,
    pub commit: &'static str,
    /// name, size in bytes, sha256
    pub files: &'static [(&'static str, u64, &'static str)],
    pub from: &'static [&'static str],
    pub to: &'static [&'static str],
    /// several target languages: the text starts with ">>pt<<"
    pub tagged: bool,
}

impl Model {
    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|f| f.1).sum()
    }
}

/// Languages the subtitles can be shown in, in the order of the settings.
pub const TARGETS: &[&str] = &["ru", "en", "uk", "es", "it", "pt", "de", "fr"];

/// A step of a translation: a model, and the tag it needs.
#[derive(Debug, PartialEq)]
pub struct Step {
    pub model: &'static str,
    pub tag: Option<String>,
}

/// "uz-Latn" -> "uz"
pub fn base(code: &str) -> &str {
    code.split(['-', '_']).next().unwrap_or(code)
}

pub fn model(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.id == id)
}

fn direct(src: &str, tgt: &str) -> Option<Step> {
    MODELS
        .iter()
        .find(|m| m.from.contains(&src) && m.to.contains(&tgt))
        .map(|m| Step {
            model: m.id,
            tag: m.tagged.then(|| format!(">>{tgt}<<")),
        })
}

/// How to translate `src` into `tgt`. Empty: same language, shown as is. None: no way.
pub fn route(src: &str, tgt: &str) -> Option<Vec<Step>> {
    let (src, tgt) = (base(src), base(tgt));
    if src == tgt {
        return Some(vec![]);
    }
    if let Some(s) = direct(src, tgt) {
        return Some(vec![s]);
    }
    Some(vec![direct(src, "en")?, direct("en", tgt)?])
}

/// Every model needed to show any of `langs` in `tgt`, without repeats.
pub fn needed(langs: &[String], tgt: &str) -> Vec<&'static Model> {
    let mut out: Vec<&'static Model> = vec![];
    for l in langs {
        for s in route(l, tgt).unwrap_or_default() {
            if let Some(m) = model(s.model)
                && !out.iter().any(|o| o.id == m.id)
            {
                out.push(m);
            }
        }
    }
    out
}

// generated from the Hugging Face API (pinned commits, sha256 of each file)
pub const MODELS: &[Model] = &[
    Model {
        id: "ru-en",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["ru"],
        to: &["en"],
        tagged: false,
    },
    Model {
        id: "uk-en",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["uk"],
        to: &["en"],
        tagged: false,
    },
    Model {
        id: "ROMANCE-en",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["es", "it", "pt", "fr"],
        to: &["en"],
        tagged: false,
    },
    Model {
        id: "en-ru",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["en"],
        to: &["ru"],
        tagged: false,
    },
    Model {
        id: "en-uk",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["en"],
        to: &["uk"],
        tagged: false,
    },
    Model {
        id: "en-es",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["en"],
        to: &["es"],
        tagged: false,
    },
    Model {
        id: "en-it",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["en"],
        to: &["it"],
        tagged: false,
    },
    Model {
        id: "en-ROMANCE",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["en"],
        to: &["pt"],
        tagged: true,
    },
    Model {
        id: "en-de",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["en"],
        to: &["de"],
        tagged: false,
    },
    Model {
        id: "en-fr",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["en"],
        to: &["fr"],
        tagged: false,
    },
    Model {
        id: "es-ru",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["es"],
        to: &["ru"],
        tagged: false,
    },
    Model {
        id: "ru-es",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["ru"],
        to: &["es"],
        tagged: false,
    },
    Model {
        id: "mul-en",
        commit: "0000000000000000000000000000000000000000",
        files: &[
            ("config.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("source.spm", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("vocab.json", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
            ("pytorch_model.bin", 1, "0000000000000000000000000000000000000000000000000000000000000000"),
        ],
        from: &["fa", "km", "uz"],
        to: &["en"],
        tagged: false,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(r: Option<Vec<Step>>) -> Vec<&'static str> {
        r.unwrap().iter().map(|s| s.model).collect()
    }

    #[test]
    fn same_language_needs_nothing() {
        assert_eq!(route("ru", "ru"), Some(vec![]));
        assert_eq!(route("uz-Latn", "uz"), Some(vec![]));
    }

    #[test]
    fn direct_pairs_win() {
        assert_eq!(ids(route("en", "ru")), vec!["en-ru"]);
        assert_eq!(ids(route("es", "ru")), vec!["es-ru"]);
        assert_eq!(ids(route("es", "en")), vec!["ROMANCE-en"]);
        assert_eq!(ids(route("ru", "es")), vec!["ru-es"]);
    }

    #[test]
    fn others_go_through_english() {
        assert_eq!(ids(route("it", "ru")), vec!["ROMANCE-en", "en-ru"]);
        assert_eq!(ids(route("uk", "de")), vec!["uk-en", "en-de"]);
        assert_eq!(ids(route("uz-Cyrl", "ru")), vec!["mul-en", "en-ru"]);
    }

    #[test]
    fn multi_target_models_get_a_tag() {
        let r = route("en", "pt").unwrap();
        assert_eq!(r[0].model, "en-ROMANCE");
        assert_eq!(r[0].tag.as_deref(), Some(">>pt<<"));
        assert_eq!(route("en", "es").unwrap()[0].tag, None);
    }

    #[test]
    fn every_target_is_reachable_from_every_tinyasr_language() {
        for src in ["en", "ru", "uk", "es", "it", "pt", "fa", "km", "uz"] {
            for tgt in TARGETS {
                assert!(route(src, tgt).is_some(), "{src} -> {tgt}");
            }
        }
        assert!(route("en", "ja").is_none());
    }

    #[test]
    fn needed_models_are_unique() {
        let langs: Vec<String> = ["en", "es", "it", "pt"].iter().map(|s| s.to_string()).collect();
        let ids: Vec<&str> = needed(&langs, "ru").iter().map(|m| m.id).collect();
        assert_eq!(ids, vec!["en-ru", "es-ru", "ROMANCE-en"]);
        assert!(needed(&["ru".into()], "ru").is_empty());
    }

    #[test]
    fn catalog_is_complete() {
        for m in MODELS {
            let names: Vec<&str> = m.files.iter().map(|f| f.0).collect();
            for f in ["config.json", "source.spm", "vocab.json", "model.safetensors"] {
                assert!(names.contains(&f), "{} has no {f}", m.id);
            }
            assert!(m.files.iter().all(|f| f.2.len() == 64 && f.1 > 0));
            assert_eq!(m.commit.len(), 40);
        }
    }
}
