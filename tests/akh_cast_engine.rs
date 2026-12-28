//! Amonkhet cast history, alternative prices, and activation rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TOOLS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCreatureActivationReduction(
            1,
        )],
    }],
    ..CardRules::EMPTY
};

const GRAVEYARD_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn graveyard_discount_pays_for_embalm_and_only_your_creature_activations() {
    let player = Player::P0;
    let tools = Card::from_name("Mind Stone").unwrap();
    let artifact = Card::from_name("Honed Khopesh").unwrap();
    let _rules = fixture_rules::activate(&[(tools, &TOOLS), (artifact, &GRAVEYARD_ARTIFACT)]);
    let mut game = scenario(player);
    let embalm = put(&mut game, player, "Aven Initiate", Zone::Graveyard);
    let returner = put(&mut game, player, "Reassembling Skeleton", Zone::Graveyard);
    let foreign = put(
        &mut game,
        player.other(),
        "Reassembling Skeleton",
        Zone::Graveyard,
    );
    let noncreature = spawn(&mut game, player, artifact, Zone::Graveyard);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 5];
    reject(&mut game, activation(embalm));

    let reducer = spawn(&mut game, player, tools, Zone::Battlefield);
    let mut missing_color = game.clone();
    missing_color.state.players[player.index()].mana = [0, 0, 0, 0, 0, 6];
    reject(&mut missing_color, activation(embalm));
    let mut departed = game.clone();
    departed.move_object(reducer, Zone::Exile);
    reject(&mut departed, activation(embalm));

    let mut return_game = game.clone();
    return_game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 0];
    act(&mut return_game, activation(returner));
    pay(&mut return_game);
    assert_eq!(return_game.state.players[player.index()].mana, [0; 6]);
    settle(&mut return_game);
    assert!(return_game.object_view(returner).tapped);
    assert!(return_game.on_battlefield(returner));

    let mut artifact_game = game.clone();
    artifact_game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut artifact_game, activation(noncreature));
    artifact_game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut artifact_game, activation(noncreature));
    pay(&mut artifact_game);
    settle(&mut artifact_game);
    assert_eq!(artifact_game.state.players[player.index()].life, 21);

    let mut opposing_game = game.clone();
    act(&mut opposing_game, Action::Pass);
    opposing_game.state.players[player.other().index()].mana = [0, 0, 1, 0, 0, 0];
    reject(&mut opposing_game, activation(foreign));

    act(&mut game, activation(embalm));
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(embalm).zone, Zone::Exile);
    settle(&mut game);
    let copies: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(copies.len(), 1);
    let copy = game.object_view(copies[0]);
    assert_eq!(copy.name, "Aven Initiate");
    assert_eq!(copy.colors, 1);
    assert!(copy.has_subtype("Zombie") && copy.keywords.contains(Keywords::FLYING));
}


const APPROACH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfRepeatedApproachFromOwnHand { skip: 2 },
            Instruction::WinGame,
            Instruction::Skip(2),
            Instruction::PutStackSourceNthFromTop(7),
            Instruction::GainLife(PlayerSet::Controller, 7),
        ],
    ),
    extras: &rustmage_core::cards::authored::CardExtras {
        record_approach_cast: true,
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn a_countered_approach_still_enables_a_later_cast_from_hand() {
    let player = Player::P0;
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &APPROACH)]);
    let mut game = scenario(player);
    let first = spawn(&mut game, player, spell, Zone::Hand);
    let second = spawn(&mut game, player, spell, Zone::Hand);
    let counter = put(&mut game, player.other(), "Counterspell", Zone::Hand);
    cast(&mut game, first, None);

    let mut no_counter = game.clone();
    settle(&mut no_counter);
    assert_eq!(no_counter.outcome(), None);
    assert_eq!(no_counter.state.players[player.index()].life, 27);
    assert_eq!(no_counter.state.players[player.index()].library[2], first);

    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(first)));
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}
