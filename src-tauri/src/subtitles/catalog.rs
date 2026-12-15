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

    /// The language check rather than a translation model.
    pub fn is_lid(&self) -> bool {
        self.id == LID.id
    }

    /// Where the file is downloaded from.
    pub fn url(&self, name: &str) -> String {
        let repo = if self.is_lid() {
            format!("openai/{}", self.id)
        } else {
            format!("Helsinki-NLP/opus-mt-{}", self.id)
        };
        format!("https://huggingface.co/{repo}/resolve/{}/{name}", self.commit)
    }
}

/// The language check: Whisper (OpenAI, MIT), of which only the language head is used.
pub const LID: Model = Model {
    id: "whisper-base",
    commit: "e37978b90ca9030d5170a5c07aadb050351a65bb",
    files: &[
        ("config.json", 1983, "a153c53883a6799b6f056b4a8d1a515c9926d03994682ba88a7616618d7da0c1"),
        ("added_tokens.json", 34604, "9715fd2243b6f06a5858b5e32950d2853f73dd5bc201aafcf76f5082a2d8acd1"),
        ("model.safetensors", 290403936, "07cadb9f25677c8d50df603e66a98fbd842cce45047139baeb16e6219a1e807b"),
    ],
    from: &[],
    to: &[],
    tagged: false,
};

/// Languages the subtitles can be shown in, in the order of the settings.
#[cfg(test)]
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
        commit: "7c84e70e05294db4fead6135d04585020413f78b",
        files: &[
            ("config.json", 1381, "5ea76c78596bce8fe005ef89e00de0924bf83e5f532ce08784ff1fcefb699f5f"),
            ("source.spm", 1080169, "745998e51ba5b058e38b7ac7765c25c43ed5c1c39cc92b27163b9b2e323c9d7c"),
            ("vocab.json", 2601758, "33e95da3be3fa3b50169c4c46693ba2f29fbf4cb29d99044bd07d72d181fa1e9"),
            ("model.safetensors", 306967352, "f73dc54675dc0da9ca6704098cadae3562f149b1f93c585f9d21c8502a760421"),
        ],
        from: &["ru"],
        to: &["en"],
        tagged: false,
    },
    Model {
        id: "uk-en",
        commit: "5c5e4e6e58d47ea2d90b657a7b0d270d06a89be2",
        files: &[
            ("config.json", 1381, "767e0b7efd335e781b1856016407265b27893d213730e16b855a45ee85e17eda"),
            ("source.spm", 1007605, "7abd810b2df512e6fe177f8732f6a0b3107614c84cc52aba20d805b4cb0d7b6b"),
            ("vocab.json", 2367710, "992107700c8d5f9c1f41fefa5f72ac99050852b39d75f979c4e59344e6d14770"),
            ("model.safetensors", 305056940, "a52221e3b5ad186534f7c5a1af9b89728db9ce437a08cb27c8c5d08cc13014fc"),
        ],
        from: &["uk"],
        to: &["en"],
        tagged: false,
    },
    Model {
        id: "ROMANCE-en",
        commit: "ddfee805aaa57f4bd198f88e8832ba2b012f9ae2",
        files: &[
            ("config.json", 1366, "b11b54220c28a64966b51864dd4bf9688a935c3b6a18bbab73810d391d6ac39f"),
            ("source.spm", 800087, "baeab21ec00d0b490382b82499ef0348235c5a8e75de28aec8290adf62b007c4"),
            ("vocab.json", 1460304, "1ffaf15a0b51f0774c1dc24a1a675859dc18fc7705ebe6a0ac45a9c560457c29"),
            ("model.safetensors", 312062580, "4933c13d13c01bc2f59e36d3419a7c44b3696b345b658a2eef5d1f3d6195b6b4"),
        ],
        from: &["es", "it", "pt", "fr"],
        to: &["en"],
        tagged: false,
    },
    Model {
        id: "en-ru",
        commit: "3ff4dbd98515ba253f08f183e0de0b7ccf189ee3",
        files: &[
            ("config.json", 1381, "d3c2614fd099bc228fc257f047e46f1c6f94cfa12dee2b1fa6c0d780e6b7de06"),
            ("source.spm", 802781, "16bebef1389a0b8ab452772c4e35b9e605e5713f8ac7baa71ca701394eaa086d"),
            ("vocab.json", 2601758, "33e95da3be3fa3b50169c4c46693ba2f29fbf4cb29d99044bd07d72d181fa1e9"),
            ("model.safetensors", 306967464, "07f5d90a45955a73412a118f0635315a28ea5a5d82522f3be008e71d452526c0"),
        ],
        from: &["en"],
        to: &["ru"],
        tagged: false,
    },
    Model {
        id: "en-uk",
        commit: "55104bebd23cd2d87761e650aa6ac7369b379d1c",
        files: &[
            ("config.json", 1381, "01e85031802ed6c76c43269c1dc8b641d20687b79cc700cce8cd6e0440af8854"),
            ("source.spm", 808645, "4dc9157e60a15b157c2f3d5f892379b03aed111c9fe8ac7cecba5f2aa56379ef"),
            ("vocab.json", 2367710, "992107700c8d5f9c1f41fefa5f72ac99050852b39d75f979c4e59344e6d14770"),
            ("model.safetensors", 305056940, "a0f3dce3522dc5c991df5b5b669c38622234f56eeb048f9ad95e4459e0ee1088"),
        ],
        from: &["en"],
        to: &["uk"],
        tagged: false,
    },
    Model {
        id: "en-es",
        commit: "fdaddf76f50fcc1583ba42f95965862a7ab30f97",
        files: &[
            ("config.json", 1473, "666ad3c2943674b6a789e311d221e44ec23e27f1bd9727930754bf773ec8e464"),
            ("source.spm", 801636, "4dd547c24816a335e7b0b2e63376a8f1b3cbfc671eda5ab808dd44fdadaa8791"),
            ("vocab.json", 1590040, "257f346d7a6b2ecceafcca8ba05648ce2fd68dfaf105fb0e913dca7198f3f6d5"),
            ("model.safetensors", 312062468, "b3ecbf954573c2fd95d05d3ad4618baf961793db0da07c2add2e8a3a6cd78d0b"),
        ],
        from: &["en"],
        to: &["es"],
        tagged: false,
    },
    Model {
        id: "en-it",
        commit: "5483bd70fe6e934c56875647d5dbad58f09bbd16",
        files: &[
            ("config.json", 1381, "e0500492a3168b45a79bb6e3f0373d0190a9e3730e83d1316628b31f1b5a50c0"),
            ("source.spm", 789468, "2efff2c37e51842c2817a6770280979b5dd803cebbe2928e576d42a888f89537"),
            ("vocab.json", 2351575, "eb0d25eea013793e15cd574a698105dc147a5d4ba522ba5ddb8fb7554c51d37b"),
            ("model.safetensors", 342912236, "7012b826195f82a68efc878b39e763d2fbf8ebb485811375e9d9632899eba7d0"),
        ],
        from: &["en"],
        to: &["it"],
        tagged: false,
    },
    Model {
        id: "en-ROMANCE",
        commit: "b20efd9837bd3779d6306ad15f053e819db31f83",
        files: &[
            ("config.json", 1403, "bcae8ed74fed77fb51c58462b62397fee6b1a1a34aece79183a0dd02ad329e71"),
            ("source.spm", 779155, "b1f89e7b05828846baf19109a61029a36838f1c4f3defc218e6aee0ee2787864"),
            ("vocab.json", 1457360, "f2ce5a92734a7859cb4e91dc9ccd823e4a71585efbe4bbfe25e96e3d4bf48f34"),
            ("model.safetensors", 312062580, "e603d2220b47dd7ea7e3bb534b0e58b84122ebd6432809d0a85fefa973893370"),
        ],
        from: &["en"],
        to: &["pt"],
        tagged: true,
    },
    Model {
        id: "en-de",
        commit: "0012d6d6ff4b4dd06bee042d3294295f0e587abd",
        files: &[
            ("config.json", 1335, "41c7890e6f6c1f72c5c626569cfe739a8362080940edbb1747f25173f541653b"),
            ("source.spm", 768489, "678f2a1177d8389f67b66299762dcc4fc567e89b07e212ba91b0c56daecf47ce"),
            ("vocab.json", 1273232, "0d70d89fee4a8b4ef99a56d712163baadcabd5600a597f71515547ee70306329"),
            ("model.safetensors", 297903668, "3fb78700bce624990eff6468d0e14fbde18a6aedac35821fa8c0c4ead5fae014"),
        ],
        from: &["en"],
        to: &["de"],
        tagged: false,
    },
    Model {
        id: "en-fr",
        commit: "c96fcd7f38a4c0d1ac9b61e255b47f3f7ff55e5e",
        files: &[
            ("config.json", 1416, "df92c371911b45282caac6101fe7e7f5d5e9af7f9a99356067ffe306278ce72b"),
            ("source.spm", 778395, "173e9f493a668fe396d599e28d414a201193094e6ffd7a4678e5aab0f6d3d838"),
            ("vocab.json", 1339166, "945c604346ce15ce4aff9001001e7f925e336d942c4087017f191871162cbdc4"),
            ("model.safetensors", 300803256, "c32d3003ced798c78b9ca90fb69c8e23ad5b4c64c500628bdf3303bbc9272816"),
        ],
        from: &["en"],
        to: &["fr"],
        tagged: false,
    },
    Model {
        id: "es-ru",
        commit: "8dd15f44a404ebd3b43be0d1d802674b50a40906",
        files: &[
            ("config.json", 1381, "4f69697599b73038d40f2eb343f72b665c805f4e46176f9d88e1b1f1caab03a6"),
            ("source.spm", 829382, "b309d8a58c506172b66c39fdd552a89792f3fb256f09e0e9a3dbfc0faefa636f"),
            ("vocab.json", 2619455, "394d9f7711c621b460487a72d82bf01c3eb72f6d4a73809d529f95e8a674bcac"),
            ("model.safetensors", 308838888, "f04363369d5c8462d9dcc68fe2fd28b5af0166939c266b3fb58113bb3a59efa6"),
        ],
        from: &["es"],
        to: &["ru"],
        tagged: false,
    },
    Model {
        id: "ru-es",
        commit: "6d7aef0aae17f047b9943932eced7abe03d4fae8",
        files: &[
            ("config.json", 1381, "00a25ebe61821488cc7070c8f7b7bfcc798f49a79e4d9d1e1fb3d7ee54c274d7"),
            ("source.spm", 1060731, "581d0ce357f10ff41e4ab32b5771068257470676ec0d555ba73f36e7e7a1c99c"),
            ("vocab.json", 2619455, "394d9f7711c621b460487a72d82bf01c3eb72f6d4a73809d529f95e8a674bcac"),
            ("model.safetensors", 308838776, "183e6ff4d90fd0e81e5db770e03ec509ca357c8c2889798b90815d0f878dfdeb"),
        ],
        from: &["ru"],
        to: &["es"],
        tagged: false,
    },
    Model {
        id: "mul-en",
        commit: "f5c88837d58e937af4fa5a77015027305e4226f5",
        files: &[
            ("config.json", 1395, "7253aeecb4f20d42ed1c6cd1fc7cfd270e3e0f5a88919a4992e8001bd50f4695"),
            ("source.spm", 706917, "c4a99ea3602b29fbf901ade8b93a45efa3d7c64eab8fc5fa812383efa327a87d"),
            ("vocab.json", 1423947, "6f223b108c7ea7622561eb943a09ffd2329f493387bf12ab0e3aa341d355f837"),
            ("model.safetensors", 310361472, "dd078a01900185a763458dd0983d08276e1e5e8c5b7628f7371feb2cc0874543"),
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
