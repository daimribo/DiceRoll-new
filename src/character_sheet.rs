use serde_json::Value::{self, Object};
use std::fs;

#[derive(Debug, Clone, Copy)]
pub enum AttributeType {
    STR,
    DEX,
    CONST,
    INT,
    WIS,
    CHAR,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DMGType {
    ACID,
    COLD,
    FIRE,
    FORCE,
    LIGHTNING,
    NECROTIC,
    POISON,
    PSYCHIC,
    RADIANT,
    THUNDER,
    BLUDGEONING,
    PIERCING,
    SLASHING,
    SPELL,
}

#[derive(Debug)]
pub struct Attributes {
    strength: u8,
    dexterity: u8,
    constitution: u8,
    intelligence: u8,
    wisdom: u8,
    charisma: u8,
}

pub struct Class {
    pub class_name: String,
    pub armor_prof: Vec<String>,
    pub weapon_prof: Vec<String>,
    pub tool_prof: Vec<String>,
    hit_die: u8,
    pub hit_points: u8,
    pub saving_throws: Vec<AttributeType>,
    pub spells: Vec<String>,
}

pub struct Ancestry {
    pub ancestry_name: String,
    pub attribute_bonus: Vec<AttributeType>,
    pub immunities: Vec<DMGType>,
    pub advantages: Vec<DMGType>,
    pub resistances: Vec<DMGType>,
    pub spells: Vec<String>,
    pub attacks: Vec<String>,
}

pub struct Race {
    pub race_name: String,
    pub darkvision: bool,
    pub languages: Vec<String>,
    pub attribute_bonus: Vec<AttributeType>,
    pub ancestry: Vec<Ancestry>,
    //pub ancestry: Vec<String>,
    pub immunities: Vec<DMGType>,
    pub resistances: Vec<DMGType>,
    pub advantages: Vec<DMGType>,
    pub spells: Vec<String>,
    pub attacks: Vec<String>,
}

pub struct Character {
    pub character_name: String,
    pub character_race: Race,
    pub character_level: u8,
    pub character_attr: Attributes,
    pub character_class: Class,
    pub character_languages: Vec<String>,
}

fn get_features(feat_obj: &Value) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    match feat_obj.get("feat_type").unwrap().as_str().unwrap() {
        "spell" => {
            let spells = feat_obj.get("spells").unwrap().as_object().unwrap();

            for (_level, spell_list) in spells {
                for spell in spell_list.as_array().unwrap() {
                    result.push(spell.as_str().unwrap().to_string());
                }
            }
        }
        "advantage" | "immunity" | "resistance" => result.push(
            feat_obj
                .get("dmg_type")
                .unwrap()
                .as_str()
                .unwrap()
                .to_string(),
        ),
        "attribute_increase" => feat_obj
            .get("attributes")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| result.push(v.as_str().unwrap().to_string()))
            .collect(),
        //"attack" =>
        _ => {}
    }

    result
}

fn match_attributetype(attribute_str: &str) -> AttributeType {
    let attribute_type = match attribute_str {
        "STR" => AttributeType::STR,
        "DEX" => AttributeType::DEX,
        "CONST" => AttributeType::CONST,
        "INT" => AttributeType::INT,
        "WIS" => AttributeType::WIS,
        "CHAR" => AttributeType::CHAR,
        _ => panic!("Unknown attribute"),
    };
    return attribute_type;
}

fn get_save(dmg_type: DMGType) -> AttributeType {
    let attribute_type = match dmg_type {
        DMGType::ACID => AttributeType::DEX,
        DMGType::COLD => AttributeType::CONST,
        DMGType::FIRE => AttributeType::DEX,
        DMGType::FORCE => AttributeType::STR,
        DMGType::LIGHTNING => AttributeType::DEX,
        DMGType::NECROTIC => AttributeType::CONST,
        DMGType::POISON => AttributeType::CONST,
        DMGType::PSYCHIC => AttributeType::INT,
        DMGType::RADIANT => AttributeType::CONST,
        DMGType::THUNDER => AttributeType::CONST,
        _ => panic!("Unknown damage type"),
    };
    return attribute_type;
}

fn match_dmgtype(dmg_type_str: &str) -> DMGType {
    let dmg_type = match dmg_type_str {
        "ACID" => DMGType::ACID,
        "COLD" => DMGType::COLD,
        "FIRE" => DMGType::FIRE,
        "FORCE" => DMGType::FORCE,
        "LIGHTNING" => DMGType::LIGHTNING,
        "NECROTIC" => DMGType::NECROTIC,
        "POISON" => DMGType::POISON,
        "PSYCHIC" => DMGType::PSYCHIC,
        "RADIANT" => DMGType::RADIANT,
        "THUNDER" => DMGType::THUNDER,
        "BLUDGEONING" => DMGType::BLUDGEONING,
        "PIERCING" => DMGType::PIERCING,
        "SLASHING" => DMGType::SLASHING,
        "SPELL" => DMGType::SPELL,
        _ => panic!("no dmg type!"),
    };
    return dmg_type;
}

fn parse_ancestry(feats: &Value, ancestry: &mut Ancestry) {
    for (feat_name, feat_data) in feats.as_object().unwrap() {
        let feat_type = feat_data.get("feat_type").unwrap().as_str().unwrap();
        match feat_type {
            "spell" => {
                ancestry.spells = get_features(feat_data);
            }
            "immunity" => {
                let immunities = get_features(feat_data);
                for immunity in immunities {
                    ancestry.immunities.push(match_dmgtype(&immunity));
                }
            }
            "resistance" => {
                let resistances = get_features(feat_data);
                for resistance in resistances {
                    ancestry.resistances.push(match_dmgtype(&resistance));
                }
            }
            "advantage" => {
                let advantages = get_features(feat_data);
                for advantage in advantages {
                    ancestry.advantages.push(match_dmgtype(&advantage));
                }
            }
            "attribute_increase" => feat_data
                .get("attributes")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    ancestry
                        .attribute_bonus
                        .push(match_attributetype(v.as_str().unwrap()))
                })
                .collect(),
            _ => {}
        }
    }
}

fn parse_race(feats: &Value, race: &mut Race) {
    for (feat_name, feat_data) in feats.as_object().unwrap() {
        let feat_type = feat_data.get("feat_type").unwrap().as_str().unwrap();
        match feat_type {
            "spell" => {
                race.spells = get_features(feat_data);
            }
            "immunity" => {
                let immunities = get_features(feat_data);
                for immunity in immunities {
                    race.immunities.push(match_dmgtype(&immunity));
                }
            }
            "resistance" => {
                let resistances = get_features(feat_data);
                for resistance in resistances {
                    race.resistances.push(match_dmgtype(&resistance));
                }
            }
            "advantage" => {
                let advantages = get_features(feat_data);
                for advantage in advantages {
                    race.advantages.push(match_dmgtype(&advantage));
                }
            }
            "ancestry" => {
                let ancestry = feat_data.as_object().unwrap();

                for (ancestor_name, ancestor_data) in ancestry {
                    if ancestor_name == "feat_type" {
                        continue;
                    }
                    let mut ancestor = Ancestry {
                        ancestry_name: ancestor_name.clone(),
                        attribute_bonus: Vec::new(),
                        immunities: Vec::new(),
                        advantages: Vec::new(),
                        resistances: Vec::new(),
                        spells: Vec::new(),
                        attacks: Vec::new(),
                    };
                    parse_ancestry(ancestor_data, &mut ancestor);
                    race.ancestry.push(ancestor);
                }
            }
            "attribute_increase" => feat_data
                .get("attributes")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    race.attribute_bonus
                        .push(match_attributetype(v.as_str().unwrap()))
                })
                .collect(),
            _ => {}
        }
    }
}

pub struct ParsedJsons {
    pub races: Vec<Race>,
    pub classes: Vec<Class>,
}

pub fn parse_jsons() -> ParsedJsons {
    let race_jsondata = fs::read_to_string("data/races.json").expect("Failed to read races.json");
    let class_jsondata =
        fs::read_to_string("data/classes.json").expect("Failed to read classes.json");
    let feat_jsondata = fs::read_to_string("data/feats.json").expect("Failed to read feats.json");

    let race_obj: Value = serde_json::from_str(&race_jsondata).expect("Invalid JSON (races)");
    let class_obj: Value = serde_json::from_str(&class_jsondata).expect("Invalid JSON (classes)");
    let feat_obj: Value = serde_json::from_str(&feat_jsondata).expect("Invalid JSON (feats)");

    let mut races: Vec<Race> = Vec::new();
    let mut classes: Vec<Class> = Vec::new();

    for (race_name, race_data) in race_obj.as_object().unwrap() {
        let mut race = Race {
            race_name: race_name.to_string(),
            darkvision: race_data["darkvision"].as_bool().unwrap(),
            languages: race_data["languages"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),
            attribute_bonus: race_data["attributes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| match_attributetype(v.as_str().unwrap()))
                .collect(),
            ancestry: Vec::new(),
            immunities: Vec::new(),
            resistances: Vec::new(),
            advantages: Vec::new(),
            spells: Vec::new(),
            attacks: Vec::new(),
        };

        parse_race(&feat_obj["race_feats"][race_name], &mut race);
        races.push(race);
    }

    for (class_name, class_data) in class_obj.as_object().unwrap() {
        let prof = class_data["prof"].as_object().unwrap();
        let mut class = Class {
            class_name: class_name.to_string(),
            armor_prof: prof["armor"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),
            weapon_prof: prof["weapons"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),
            tool_prof: prof["tools"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),
            hit_die: class_data["hit_die"].as_u64().unwrap() as u8,
            saving_throws: prof["saving_throws"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| match_attributetype(v.as_str().unwrap()))
                .collect(),
            hit_points: 0,
            spells: Vec::new(),
        };
        classes.push(class);
    }

    ParsedJsons {
        races: races,
        classes: classes,
    }
}

/*impl Character {
    pub fn new(character_name: &str, race_name: &str, class_name: &str) -> Self {
        let race = Self::get_race(race_name);
        let class = Self::get_class(class_name);

        let attr = Attributes {
            strength: 0,
            dexterity: 0,
            constitution: 0,
            intelligence: 0,
            wisdom: 0,
            charisma: 0,
        };

        let mut character = Self {
            character_name: character_name.to_string(),
            character_race: race,
            character_level: 1,
            character_attr: attr,
            character_class: class,
            character_languages: Vec::new(),
        };

        for i in 0..character.character_race.attribute_bonus.len() {
            character.get_attribute_bonus(character.character_race.attribute_bonus[i]);
        }
        for language in character.character_race.race_languages.clone() {
            character.character_languages.push(language);
        }

        character
    }

    pub fn level_up(&mut self) {
        let feat_data = fs::read_to_string("data/feats.json").expect("Failed to read feats.json");
        let feat_obj: Value = serde_json::from_str(&feat_data).expect("Invalid JSON");
        let f = feat_obj.get("race_feats").unwrap()[self.character_race.name.clone()]
            .as_object()
            .unwrap();

        self.character_level += 1;

        for (feat_name, feat) in f {
            let feat_type = feat["feat_type"].as_str().unwrap();
            if feat_type == "spell" {
                if feat["spells"][self.character_level.to_string()]
                    .as_array()
                    .is_some()
                {
                    let a = feat["spells"][self.character_level.to_string()]
                        .as_array()
                        .unwrap();

                    for spell_name in a {
                        self.character_race
                            .race_spells
                            .push(spell_name.as_str().unwrap().to_string());
                    }
                }
            }
        }
    }

    fn get_attribute_bonus(&mut self, attr: AttributeType) {
        match attr {
            AttributeType::STR => self.character_attr.strength += 1,
            AttributeType::DEX => self.character_attr.dexterity += 1,
            AttributeType::CONST => self.character_attr.constitution += 1,
            AttributeType::INT => self.character_attr.intelligence += 1,
            AttributeType::WIS => self.character_attr.wisdom += 1,
            AttributeType::CHAR => self.character_attr.charisma += 1,
        }
    }

    fn get_race(race_name: &str) -> Race {
        let race_data = fs::read_to_string("data/races.json").expect("Failed to read races.json");
        let feat_data = fs::read_to_string("data/feats.json").expect("Failed to read feats.json");

        let race_obj: Value = serde_json::from_str(&race_data).expect("Invalid JSON");
        let feat_obj: Value = serde_json::from_str(&feat_data).expect("Invalid JSON");
        let r = race_obj.get(race_name).unwrap();
        let f = feat_obj.get("race_feats").unwrap()[race_name]
            .as_object()
            .unwrap();

        let mut race_immunities: Vec<DMGType> = Vec::new();
        let mut race_resistances: Vec<DMGType> = Vec::new();
        let mut race_spells: Vec<String> = Vec::new();
        let mut race_attacks: Vec<String> = Vec::new();

        for (feat_name, feat) in f {
            let feat_type = feat["feat_type"].as_str();

            if feat_type == Some("immunity") || feat_type == Some("resistance") {
                let a = feat["dmg_type"].as_str().unwrap();
                let dmg_type = Self::match_dmgtype(a);
                if feat_type == Some("immunity") {
                    race_immunities.push(dmg_type);
                    race_immunities.sort();
                    race_immunities.dedup();
                } else {
                    race_resistances.push(dmg_type);
                    race_resistances.sort();
                    race_resistances.dedup();
                }
            } else if feat_type == Some("spell") {
                let a = feat["spells"]["1"].as_array().unwrap();
                for spell_name in a {
                    race_spells.push(spell_name.as_str().unwrap().to_string());
                }
            } else if feat_type == Some("ancestry") {
                let a = feat["types"].as_array().unwrap();
                for types in a {
                    let type_feats = types.as_object().unwrap()["feats"].as_array().unwrap();
                    for ancestry_feats in type_feats {
                        let feat_items = ancestry_feats.as_object().unwrap()["attack_name"]
                            .as_str()
                            .unwrap()
                            .to_string();
                        race_attacks.push(feat_items);
                    }
                }
            }
        }

        Race {
            race_name: race_name.to_string(),
            darkvision: r["darkvision"].as_bool().unwrap(),
            attribute_bonus: r["attributes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| Self::match_attributetype(v.as_str().unwrap()))
                .collect(),
            race_immunities,
            race_resistances,
            race_languages: r["languages"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),
            race_spells: race_spells,
            race_attacks: race_attacks,
        }
    }

    fn get_class(class_name: &str) -> Class {
        let data = fs::read_to_string("data/classes.json").unwrap();
        let feat_data = fs::read_to_string("data/feats.json").expect("Failed to read feats.json");

        let class_obj: Value = serde_json::from_str(&data).unwrap();
        let feat_obj: Value = serde_json::from_str(&feat_data).expect("Invalid JSON");

        let c = class_obj.get(class_name).unwrap();
        let p = c.get("prof").unwrap();
        let f = feat_obj.get("class_feats").unwrap()[class_name]["1"]
            .as_object()
            .unwrap();

        let mut class_spells: Vec<String> = Vec::new();

        for (feat_name, feat) in f {
            let feat_type = feat["feat_type"].as_str().unwrap();
            if feat_type == "spell" {
                let spells = feat["spells"].as_array().unwrap();
                for spell in spells {
                    class_spells.push(spell.as_str().unwrap().to_string());
                }
            }
        }

        Class {
            class_name: class_name.to_string(),

            armor_prof: p["armor"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),

            weapon_prof: p["weapons"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),

            tool_prof: p["tools"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect(),

            hit_die: c["hit_die"].as_u64().unwrap() as u8,
            hit_points: c["hit_die"].as_u64().unwrap() as u8,

            saving_throws: p["saving_throws"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| Self::match_attributetype(v.as_str().unwrap()))
                .collect(),
            class_spells: class_spells,
        }
    }
}*/
