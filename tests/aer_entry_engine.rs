//! Entry-counter providers use the entrant's effective creature types.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const MIMIC: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::ChosenCreatureType],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OtherControlledChosenCreatureEntryCounter],
        },
    ],
    ..CardRules::EMPTY
};

fn bear(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(
        game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::printed("Bear")),
        },
    );
    settle(game);
}

#[test]
fn chosen_type_entry_counters_consider_live_types_and_only_other_creatures() {
    let actor = Player::P0;
    let definition = Card::from_name("Adaptive Automaton").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &MIMIC)]);
    let mut game = scenario(actor);
    let mimic = spawn(&mut game, actor, definition, Zone::Hand);
    let ordinary = put(&mut game, actor, "Hill Giant", Zone::Hand);
    let matching = put(&mut game, actor, "Grizzly Bears", Zone::Hand);
    let adaptation = put(&mut game, actor, "Arcane Adaptation", Zone::Hand);
    let modified = put(&mut game, actor, "Spirited Companion", Zone::Hand);

    cast(&mut game, mimic, None);
    bear(&mut game);
    assert!(game.has_subtype(mimic, "Bear"));
    assert!(game.state.static_sources.contains(&mimic));
    assert_eq!(game.object_view(mimic).counters.plus_one, 0);

    cast(&mut game, ordinary, None);
    settle(&mut game);
    assert_eq!(game.object_view(ordinary).counters.plus_one, 0);
    cast(&mut game, matching, None);
    settle(&mut game);
    assert_eq!(game.object_view(matching).counters.plus_one, 1);

    cast(&mut game, adaptation, None);
    bear(&mut game);
    cast(&mut game, modified, None);
    settle(&mut game);
    assert!(game.has_subtype(modified, "Bear"));
    assert_eq!(game.object_view(modified).counters.plus_one, 1);
}
