mod character_sheet;

use character_sheet::Character;
use color_eyre::owo_colors::AnsiColors::White;
use ratatui::style::palette::tailwind::{SLATE, WHITE};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Text;
use ratatui::widgets::{Block, Paragraph, Widget, Wrap};
use ratatui::{DefaultTerminal, Frame};

//TRY CREATING CHARACTER CREATION MENU TO HANDLE ATTRIBUTES!!!
//THEN LEARN HOW TO HANDLE JSON FEATURE READING

fn main() -> color_eyre::Result<()> {
    let mut new_character = Character::new("Josuke Higashikata", "dragonborn", "paladin");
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
    );

    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let character_creation_menu = construct_character_creation_menu();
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
    let title = Block::bordered()
        .title(menu.title.as_str())
        .style(Style::new().blue().on_black().bold());

    frame.render_widget(title, frame.area());
}

struct CharacterCreationMenuElements {
    title: String,
}

fn construct_character_creation_menu() -> CharacterCreationMenuElements {
    let title = "CHARACTER CREATION MENU";

    CharacterCreationMenuElements {
        title: title.to_string(),
    }
}
