//! Optional private zone searches with independent exact name slots.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const NAMES: [&str; 2] = ["Short Bow", "Swiftfoot Boots"];
const FIND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchGraveyardHandLibraryForNames(NAMES)],
    ),
    ..CardRules::EMPTY
};
const WATCH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::NontokenEquipment,
            other: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn begin(game: &mut Game, player: Player, source: Card) {
    let spell = spawn(game, player, source, Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(
        game.observe(player)
            .hand_library_search
            .unwrap()
            .choosing_zones
    );
}

fn zones(graveyard: bool, hand: bool, library: bool) -> Action {
    Action::ChooseGraveyardHandLibrarySearchZones {
        graveyard,
        hand,
        library,
    }
}

fn finish_timestamps(game: &mut Game) {
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ChooseEntryTimestamp { .. }))
    {
        act(game, action);
    }
}

#[test]
fn one_card_per_name_enters_in_one_batch_across_the_selected_zones() {
    let spell = Card::from_name("Opt").unwrap();
    let observer = Card::from_name("Authority of the Consuls").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &FIND), (observer, &WATCH)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    spawn(&mut game, player, observer, Zone::Battlefield);
    let bow = put(&mut game, player, NAMES[0], Zone::Hand);
    let duplicate = put(&mut game, player, NAMES[0], Zone::Graveyard);
    let boots = put(&mut game, player, NAMES[1], Zone::Graveyard);
    let library_boots = put(&mut game, player, NAMES[1], Zone::Library);
    let opposing_bow = put(&mut game, opponent, NAMES[0], Zone::Graveyard);
    let rng = game.state.rng;
    begin(&mut game, player, spell);
    act(&mut game, zones(true, true, false));
    for card in [library_boots, opposing_bow] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    Game::take_choice_checks();
    game.apply(player, Action::ChooseSearch { card: bow })
        .unwrap();
    assert_eq!(Game::take_choice_checks(), 1);
    reject(&mut game, Action::ChooseSearch { card: duplicate });
    act(&mut game, Action::ChooseSearch { card: boots });

    let view = game.observe(player).hand_library_search.unwrap();
    assert_eq!(view.names, Some(NAMES));
    assert_eq!(
        view.named_selections,
        Some([bow, boots].map(|card| Some(game.object_ref(card))))
    );
    let public = game.observe(opponent).hand_library_search.unwrap();
    assert!(public.cards.is_none() && public.named_selections.is_none());
    assert_eq!(game.object_view(bow).zone, Zone::Hand);
    assert_eq!(game.object_view(boots).zone, Zone::Graveyard);

    let root = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::FinishSearch)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&root).unwrap();
    assert_eq!(indexed.snapshot(), root);
    finish_timestamps(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bow).zone, Zone::Battlefield);
    assert_eq!(game.object_view(boots).zone, Zone::Battlefield);
    assert_eq!(game.object_view(duplicate).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing_bow).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.rng, rng);
}

#[test]
fn choosing_to_search_the_library_shuffles_even_if_nothing_is_found() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &FIND)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let rng = game.state.rng;
    begin(&mut game, player, spell);
    let mut declined = game.clone();
    act(&mut declined, Action::FinishSearch);
    assert_eq!(declined.state.rng, rng);

    act(&mut game, zones(false, false, true));
    act(&mut game, Action::FinishSearch);
    assert_ne!(game.state.rng, rng);
}

#[test]
fn private_name_search_uses_other_controlled_creatures_live_names() {
    const NAMED_CREATURE_SEARCH: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::NameOfOtherControlledCreature,
                    maximum: 1,
                    destination: SearchDestination::Hand,
                    tapped: false,
                    reveal: true,
                }),
            ],
        }],
        ..CardRules::EMPTY
    };

    let card = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(card, &NAMED_CREATURE_SEARCH)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let decoy = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let opponent_only = put(&mut game, player, "Hill Giant", Zone::Library);
    let match_card = put(&mut game, player, "Treasure Map", Zone::Library);
    put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let changed = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let source = spawn(&mut game, player, card, Zone::Hand);

    let map = Card::from_name("Treasure Map").unwrap();
    game.set_copy_recipe(
        game.object_ref(changed),
        CopyRecipe::new(map).with_exceptions(CopyExceptions {
            add_card_types: 1,
            base: Some((2, 2)),
            ..CopyExceptions::NONE
        }),
    );
    cast(&mut game, source, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    assert!(matches!(game.state.pending, Pending::EffectOptional { .. }));
    let rng = game.state.rng;
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.state.rng, rng);

    let mut no_matching_creature = game.clone();
    no_matching_creature.move_object(changed, Zone::Graveyard);
    act(
        &mut no_matching_creature,
        Action::ChooseOptional { accept: true },
    );
    reject(
        &mut no_matching_creature,
        Action::ChooseSearch { card: match_card },
    );
    act(&mut no_matching_creature, Action::FinishSearch);
    assert_ne!(no_matching_creature.state.rng, rng);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(opponent).search_choice.is_none());
    assert!(game.observe(player).search_choice.is_some());
    reject(&mut game, Action::ChooseSearch { card: decoy });
    reject(
        &mut game,
        Action::ChooseSearch {
            card: opponent_only,
        },
    );
    act(&mut game, Action::ChooseSearch { card: match_card });
    assert!(game.observe(opponent).zone_reveals.is_empty());
    act(&mut game, Action::FinishSearch);
    assert_ne!(game.state.rng, rng);
    assert_eq!(game.object_view(match_card).zone, Zone::Hand);
    assert_eq!(game.observe(opponent).zone_reveals[0].card, map);
}
