mod character_sheet;

use character_sheet::Character;
use crossterm::event::{KeyCode, KeyEventKind};
use ratatui::layout::HorizontalAlignment::Center;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::palette::tailwind::{SLATE, WHITE};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Text;
use ratatui::widgets::{Block, Paragraph, Tabs};
use ratatui::{DefaultTerminal, Frame, symbols};

use crate::character_sheet::ParsedJsons;
use crate::character_sheet::parse_jsons;

use std::fmt::Alignment;
use std::fs::File;
use std::io::Write;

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

    let data: ParsedJsons = parse_jsons();
    let mut log = File::create("data.log")?;

    for race in &data.races {
        let _ = writeln!(
            log,
            "*{}*\nancestry: {:?}\ndarkvision? {}\nthis race knows: {:?}\nattribute bonus: {:?}\nimmunities: {:?}\nresistances: {:?}\nadvantages: {:?}\nspells: {:?}\nattacks: {:?}\n",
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
    for class in &data.classes {
        let _ = writeln!(
            log,
            "*{}*\narmor proficiency: {:?}\nweapons proficiency: {:?}\ntools proficiency: {:?}\nsaving throws: {:?}",
            class.class_name,
            class.armor_prof,
            class.weapon_prof,
            class.tool_prof,
            class.saving_throws
        );
    }

    color_eyre::install()?;
    ratatui::run(|terminal| app(terminal, &data))?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal, data: &ParsedJsons) -> std::io::Result<()> {
    let mut selected_tab: usize = 0;
    loop {
        terminal.draw(|frame| {
            render(frame, data, selected_tab);
        })?;
        if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
            if key.code == crossterm::event::KeyCode::Char('q') {
                break Ok(());
            }
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Left => selected_tab = (selected_tab + 2 - 1) % 2,
                    KeyCode::Right => selected_tab = (selected_tab + 1) % 2,
                    _ => {}
                }
            }
        }
    }
}

fn render(frame: &mut Frame, data: &ParsedJsons, selected_tab: usize) {
    let main_block = Block::bordered()
        .title("CHARACTER CREATION MENU")
        .style(Style::new().blue().on_black().bold());

    let character_info_block = Block::bordered()
        .title("CHARACTER")
        .style(Style::new().red().bold());

    let character_info_text = Text::from(format!(
        "NAME: \nRACE: \nCLASS: ",
        //&menu.character.character_name,
        //&menu.character.character_race.race_name,
        //&menu.character.character_class.class_name,
    ));
    let data_tabs = Tabs::new(vec!["RACE", "CLASS"])
        .style(Color::White)
        .highlight_style(Style::default().magenta().on_black().bold())
        .select(selected_tab)
        .divider(symbols::DOT)
        .padding(" ", " ");

    let [left, right] =
        Layout::horizontal([Constraint::Percentage(50); 2]).areas(main_block.inner(frame.area()));
    let [right_top, right_bottom] = Layout::vertical([Constraint::Percentage(60); 2]).areas(right);
    let [left_top, left_bottom] = Layout::vertical([Constraint::Percentage(60); 2]).areas(left);
    let inside_character_info_block = character_info_block.inner(left_top);

    frame.render_widget(main_block, frame.area());
    frame.render_widget(character_info_block, left_top);
    frame.render_widget(character_info_text, inside_character_info_block);
    frame.render_widget(data_tabs, right_top);
}

pub fn render_chracter_creation_menu_content(frame: &mut Frame, area: Rect, selected_tab: usize) {
    let text = match selected_tab {
        0 => "Great terminal interfaces start with a single widget.".into(),
        1 => "In the terminal, we don't just render widgets; we create dreams.".into(),
        2 => "Render boldly, style with purpose.".bold(),
        _ => unreachable!(),
    };
    let block = Paragraph::new(text)
        .alignment(Center)
        .block(Block::bordered());
    frame.render_widget(block, area);
}

/*struct CharacterCreationMenuElements {
    main_title: String,
    character_info_title: String,
}*/

/*fn construct_character_creation_menu(character: Character) -> CharacterCreationMenuElements {
    let main_title = "CHARACTER CREATION MENU";
    let character_info_title = "CHARACTER";

    CharacterCreationMenuElements {
        main_title: main_title.to_string(),
        character_info_title: character_info_title.to_string(),
    }
}*/
