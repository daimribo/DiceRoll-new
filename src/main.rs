mod character_sheet;

use character_sheet::Character;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::palette::tailwind::{SLATE, WHITE};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Text, ToText};
use ratatui::widgets::{Block, Paragraph, Widget, Wrap};
use ratatui::{DefaultTerminal, Frame};

use crate::character_sheet::ParsedJsons;
use crate::character_sheet::parse_jsons;

//TRY CREATING CHARACTER CREATION MENU TO HANDLE ATTRIBUTES!!!
//THEN LEARN HOW TO HANDLE JSON FEATURE READING

fn main() -> color_eyre::Result<()> {
    /*let mut new_character = Character::new("Josuke Higashikata", "dragonborn", "paladin");
    new_character.level_up();
    new_character.level_up();

    println!(
        "\n{}'s race is {}, level is {} and class is {} so {:?}",
        new_character.character_name,
        new_character.character_race.race_name,
        new_character.character_level,
        new_character.character_class.class_name,
        new_character.character_attr
    );
    println!(
        "\nThey are proficient in {:?} armor, in {:?} weapons and in {:?} tools.",
        new_character.character_class.armor_prof,
        new_character.character_class.weapon_prof,
        new_character.character_class.tool_prof
    );
    println!(
        "\nimmunities : {:?}, resistances : {:?}, They speak : {:?}",
        new_character.character_race.race_immunities,
        new_character.character_race.race_resistances,
        new_character.character_languages
    );
    println!(
        "\nThey can cast: {:?},{:?}, their race attacks are {:?}",
        new_character.character_race.race_spells,
        new_character.character_class.class_spells,
        new_character.character_race.race_attacks
    );*/

    let all_data: ParsedJsons = parse_jsons();

    for race in all_data.races {
        println!(
            "{}, ancestry: {:?}, darkvision? {}, this race knows: {:?} attribute bonus: {:?},
             immunities: {:?}, resistances: {:?}, advantages: {:?}, spells: {:?}, attacks: {:?}\n",
            race.race_name,
            race.ancestry,
            race.darkvision,
            race.race_languages,
            race.attribute_bonus,
            race.race_immunities,
            race.race_resistances,
            race.race_advantages,
            race.race_spells,
            race.race_attacks
        );
    }
    for class in all_data.classes {
        println!(
            "{}, armor proficiency: {:?}, weapons proficiency: {:?}, tools proficiency: {:?}, saving throws: {:?}",
            class.class_name,
            class.armor_prof,
            class.weapon_prof,
            class.tool_prof,
            class.saving_throws
        )
    }

    color_eyre::install()?;
    //ratatui::run(|terminal| app(terminal, new_character))?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal, character: Character) -> std::io::Result<()> {
    let character_creation_menu = construct_character_creation_menu(character);
    loop {
        terminal.draw(|frame| {
            render(frame, &character_creation_menu);
        })?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame, menu: &CharacterCreationMenuElements) {
    let main_block = Block::bordered()
        .title(menu.main_title.as_str())
        .style(Style::new().blue().on_black().bold());

    let character_info_block = Block::bordered()
        .title(menu.character_info_title.as_str())
        .style(Style::new().red().bold());

    let character_info_text = Text::from(format!(
        "NAME: {}\nRACE: {}\nCLASS: {}",
        &menu.character.character_name,
        &menu.character.character_race.race_name,
        &menu.character.character_class.class_name,
    ));

    let [left, right] =
        Layout::horizontal([Constraint::Percentage(50); 2]).areas(main_block.inner(frame.area()));
    let [left_top, left_bottom] = Layout::vertical([Constraint::Percentage(60); 2]).areas(left);
    let inside_character_info_block = character_info_block.inner(left_top);

    frame.render_widget(main_block, frame.area());
    frame.render_widget(character_info_block, left_top);
    frame.render_widget(character_info_text, inside_character_info_block);
}

struct CharacterCreationMenuElements {
    main_title: String,
    character_info_title: String,
    character: Character,
}

fn construct_character_creation_menu(character: Character) -> CharacterCreationMenuElements {
    let main_title = "CHARACTER CREATION MENU";
    let character_info_title = "CHARACTER";

    CharacterCreationMenuElements {
        main_title: main_title.to_string(),
        character_info_title: character_info_title.to_string(),
        character: character,
    }
}
