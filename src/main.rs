mod character_sheet;

use character_sheet::Character;
use crossterm::event::{KeyCode, KeyEventKind};
use ratatui::layout::HorizontalAlignment::Center;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Text, ToText};
use ratatui::widgets::{Block, List, ListState, Paragraph, Tabs};
use ratatui::{DefaultTerminal, Frame, symbols};

use crate::character_sheet::{Class, ParsedJsons, Race, parse_jsons};

use std::fmt::Display;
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
        new_character.character_race.name,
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

    let _ = writeln!(log, "==RACES==");

    for race in &data.races {
        let _ = writeln!(
            log,
            "={}=\ndarkvision? {}\nthis race knows: {:?}\nattribute bonus: {:?}\nimmunities: {:?}\nresistances: {:?}\nadvantages: {:?}\nspells: {:?}\nattacks: {:?}\n",
            race.race_name,
            race.darkvision,
            race.languages,
            race.attribute_bonus,
            race.immunities,
            race.resistances,
            race.advantages,
            race.spells,
            race.attacks
        );
        let _ = writeln!(log, "={}'s subraces=", race.race_name);
        for ancestor in &race.ancestry {
            let _ = writeln!(
                log,
                "={}=\nattribute bonus: {:?}\nimmunities: {:?}\nresistances: {:?}\nadvantages: {:?}\nspells: {:?}\nattacks: {:?}\n",
                ancestor.ancestry_name,
                ancestor.attribute_bonus,
                ancestor.immunities,
                ancestor.resistances,
                ancestor.advantages,
                ancestor.spells,
                ancestor.attacks
            );
        }
        let _ = writeln!(log, "====\n");
    }
    let _ = writeln!(log, "==CLASSES==");
    for class in &data.classes {
        let _ = writeln!(
            log,
            "={}=\narmor proficiency: {:?}\nweapons proficiency: {:?}\ntools proficiency: {:?}\nsaving throws: {:?}",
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

    let mut list_selection_race = ListState::default().with_selected(Some(0));
    let mut list_selection_ancestry = ListState::default().with_selected(Some(0));
    let mut list_selection_class = ListState::default().with_selected(Some(0));

    loop {
        terminal.draw(|frame| {
            render(
                frame,
                data,
                selected_tab,
                &mut list_selection_race,
                &mut list_selection_ancestry,
                &mut list_selection_class,
            );
        })?;

        if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
            if key.kind == KeyEventKind::Press {
                let selected_tab_list = match selected_tab {
                    0 => &mut list_selection_race,
                    1 => &mut list_selection_ancestry,
                    2 => &mut list_selection_class,
                    _ => panic!("no such tab!"),
                };
                match key.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Left => selected_tab = (selected_tab + 3 - 1) % 3,
                    KeyCode::Right => selected_tab = (selected_tab + 1) % 3,
                    KeyCode::Up => selected_tab_list.select_previous(),
                    KeyCode::Down => selected_tab_list.select_next(),
                    _ => {}
                }
            }
        }
    }
}

fn render(
    frame: &mut Frame,
    data: &ParsedJsons,
    selected_tab: usize,
    list_selection_race: &mut ListState,
    list_selection_ancestry: &mut ListState,
    list_selection_class: &mut ListState,
) {
    let main_block = Block::bordered()
        .title("CHARACTER CREATION MENU")
        .style(Style::new().blue().on_black().bold());

    let character_info_block = Block::bordered()
        .title("CHARACTER")
        .style(Style::new().red().bold());

    let mut ancestry_selection = "none".to_string();
    if data.races[list_selection_race.selected().unwrap_or(0)]
        .ancestry
        .len()
        != 0
    {
        ancestry_selection = data.races[list_selection_race.selected().unwrap_or(0)].ancestry
            [list_selection_ancestry.selected().unwrap_or(0)]
        .ancestry_name
        .clone();
    }
    let character_info_text = Text::from(format!(
        "NAME: \nRACE: {}\nANCESTRY: {}\nCLASS: {}",
        data.races[list_selection_race.selected().unwrap_or(0)].race_name,
        ancestry_selection,
        data.classes[list_selection_class.selected().unwrap_or(0)].class_name,
    ));
    let data_tabs = Tabs::new(vec!["RACE", "ANCESTRY", "CLASS"])
        .style(Color::White)
        .highlight_style(Style::default().magenta().on_black().bold())
        .select(selected_tab)
        .divider(symbols::DOT)
        .padding(" ", " ");

    let tabs_block = Block::bordered().style(Style::new().white().bold());

    let [left, right] =
        Layout::horizontal([Constraint::Percentage(50); 2]).areas(main_block.inner(frame.area()));
    let [right_top, right_bottom] = Layout::vertical([Constraint::Percentage(60); 2]).areas(right);
    let [left_top, left_bottom] = Layout::vertical([Constraint::Percentage(60); 2]).areas(left);
    let inside_character_info_block = character_info_block.inner(left_top);
    let inside_data_tabs = tabs_block.inner(right_top);

    render_character_creation_menu_content(
        frame,
        inside_data_tabs,
        selected_tab,
        list_selection_race,
        list_selection_ancestry,
        list_selection_class,
        data,
    );

    frame.render_widget(main_block, frame.area());
    frame.render_widget(character_info_block, left_top);
    frame.render_widget(character_info_text, inside_character_info_block);
    frame.render_widget(tabs_block, right_top);
    frame.render_widget(data_tabs, right_top);
}

fn render_race_list(
    frame: &mut Frame,
    area: Rect,
    list_selection: &mut ListState,
    race_data: &Vec<Race>,
) {
    let mut items: Vec<String> = Vec::new();
    for race in race_data {
        items.push(race.race_name.to_string());
    }
    let list = List::new(items)
        .style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, area, list_selection);
}

fn render_ancestry_list(
    frame: &mut Frame,
    area: Rect,
    list_selection: &mut ListState,
    selected_race: &Race,
) {
    let mut items: Vec<String> = Vec::new();
    if selected_race.ancestry.len() != 0 {
        for ancestor in &selected_race.ancestry {
            items.push(ancestor.ancestry_name.clone());
        }
    } else {
        items.push("race has no ancestry!".to_string());
    }

    let list = List::new(items)
        .style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, area, list_selection);
}

fn render_class_list(
    frame: &mut Frame,
    area: Rect,
    list_selection: &mut ListState,
    class_data: &Vec<Class>,
) {
    let mut items: Vec<String> = Vec::new();
    for class in class_data {
        items.push(class.class_name.to_string());
    }
    let list = List::new(items)
        .style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, area, list_selection);
}

fn render_character_creation_menu_content(
    frame: &mut Frame,
    area: Rect,
    selected_tab: usize,
    list_selection_race: &mut ListState,
    list_selection_ancestry: &mut ListState,
    list_selection_class: &mut ListState,
    data: &ParsedJsons,
) {
    match selected_tab {
        0 => render_race_list(frame, area, list_selection_race, &data.races),
        1 => render_ancestry_list(
            frame,
            area,
            list_selection_ancestry,
            &data.races[list_selection_race.selected().unwrap_or(0)],
        ),
        2 => render_class_list(frame, area, list_selection_class, &data.classes),
        _ => unreachable!(),
    }
}
