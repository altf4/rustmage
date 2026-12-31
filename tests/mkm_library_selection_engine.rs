//! Qualified searches and public destinations after private library selections.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::Kinds(1 | 2),
            maximum: 1,
            destination: SearchDestination::BattlefieldIfLandElseHand,
            tapped: true,
            reveal: true,
        })],
    ),
    ..CardRules::EMPTY
};

const LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(1),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(6),
            destination: LibraryPickDestination::MayEnterBattlefield {
                maximum_mana_value: 2,
                keywords: Keywords::HASTE,
            },
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
const LOOK_FOR_LEGEND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Legendary,
                    LibrarySelectionFilter::Kinds(1),
                ]),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(6),
            destination: LibraryPickDestination::ExileCastFreeThisTurn,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
const EXCESS_LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            Instruction::DamageForExcess(AmountValue::Fixed(5)),
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::ExcessDamage),
                destination: LibraryPickDestination::ExilePlayThisTurn,
                public: false,
                maximum_mana_value: None,
            }),
        ],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn start(game: &mut Game, player: Player) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    let spell = put(game, player, "Opt", Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn pass_end_of_turn(game: &mut Game) {
    game.state.step = Step::End;
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn qualified_search_reveals_before_lands_enter_tapped_or_creatures_go_to_hand() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &SEARCH)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let land = put(&mut game, player, "Cavern of Souls", Zone::Library);
        let creature = put(&mut game, player, "Bear Cub", Zone::Library);
        let other = put(&mut game, player, "Shock", Zone::Library);
        let enemy_land = put(&mut game, opponent, "Island", Zone::Library);
        start(&mut game, player);
        assert!(game.observe(player).search_choice.is_some());
        assert!(game.observe(opponent).search_choice.is_none());
        reject(&mut game, Action::ChooseSearch { card: other });
        reject(&mut game, Action::ChooseSearch { card: enemy_land });

        let rng = game.state.rng;
        let mut missed = game.clone();
        act(&mut missed, Action::FinishSearch);
        assert!(missed.observe(opponent).zone_reveals.is_empty());
        assert_ne!(missed.state.rng, rng);

        let mut hand = game.clone();
        act(&mut hand, Action::ChooseSearch { card: creature });
        assert!(hand.observe(opponent).zone_reveals.is_empty());
        act(&mut hand, Action::FinishSearch);
        let public = hand.observe(opponent);
        assert_eq!(
            public.zone_reveals,
            [ZoneRevealView {
                card: named("Bear Cub"),
                owner: player,
                from: Zone::Library,
            }]
        );
        assert!(
            public
                .objects
                .iter()
                .any(|object| { object.id == creature && object.zone == Zone::Hand })
        );
        assert_ne!(hand.state.rng, rng);

        act(&mut game, Action::ChooseSearch { card: land });
        assert!(game.observe(opponent).zone_reveals.is_empty());
        let snapshot = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::FinishSearch)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, Action::FinishSearch);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(
            game.observe(opponent).zone_reveals,
            [ZoneRevealView {
                card: named("Cavern of Souls"),
                owner: player,
                from: Zone::Library,
            }]
        );
        assert_eq!(game.object_view(land).zone, Zone::Library);
        choose(&mut game, |action| {
            matches!(action, Action::ChooseEntryValue { .. })
        });
        let entered = game.object_view(land);
        assert_eq!(entered.zone, Zone::Battlefield);
        assert_eq!(entered.controller, player);
        assert!(entered.tapped);
        assert_ne!(game.state.rng, rng);
    }
}

fn select(game: &mut Game, card: CardId) {
    act(game, Action::SelectLibrary { card });
    act(game, Action::FinishLibrarySelection);
}

#[test]
fn actual_excess_sizes_the_private_look_and_the_chosen_land_can_be_played() {
    let _rules = fixture_rules::activate(&[(named("Shock"), &EXCESS_LOOK)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[creature as usize].damage = 1;
    let [outside, other, land, top] = ["Plains", "Island", "Forest", "Mountain"]
        .map(|name| put(&mut game, p, name, Zone::Library));
    let unrelated_land = put(&mut game, p, "Forest", Zone::Exile);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    let mut shielded = game.clone();
    shielded.add_counter(creature, CounterKind::Shield, 1);
    cast(&mut shielded, spell, Some(Target::Card(creature)));
    settle(&mut shielded);
    assert_eq!(shielded.top_library_card(p), Some(top));
    assert!(shielded.on_battlefield(creature));
    assert!(shielded.observe(p).library_selection.is_none());

    cast(&mut game, spell, Some(Target::Card(creature)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let look = game.observe(p).library_selection.unwrap();
    assert_eq!(
        look.remaining
            .iter()
            .map(|card| card.id)
            .collect::<Vec<_>>(),
        [top, land, other]
    );
    assert!(game.observe(p.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: outside });
    select(&mut game, land);
    assert_remainder(&game, p, vec![other, top], outside);
    reject(
        &mut game,
        Action::PlayLand {
            card: unrelated_land,
        },
    );
    act(&mut game, Action::PlayLand { card: land });
    assert!(game.on_battlefield(land));
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn private_legendary_selection_grants_one_exact_free_cast_for_the_turn() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &LOOK_FOR_LEGEND)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let unrelated = put(&mut game, p, "Trostani, Three Whispers", Zone::Exile);
    let [
        outside,
        basic,
        nonlegend,
        noncreature,
        other,
        selected,
        another,
    ] = [
        "Trostani, Three Whispers",
        "Forest",
        "Hill Giant",
        "The Enigma Jewel",
        "Island",
        "Trostani, Three Whispers",
        "Mountain",
    ]
    .map(|name| put(&mut game, p, name, Zone::Library));
    start(&mut game, p);
    assert!(game.observe(p.other()).library_selection.is_none());
    assert_eq!(
        game.observe(p)
            .library_selection
            .unwrap()
            .candidates
            .iter()
            .map(|row| row.card)
            .collect::<Vec<_>>(),
        [selected],
    );
    reject(&mut game, Action::SelectLibrary { card: outside });
    reject(&mut game, Action::SelectLibrary { card: nonlegend });
    reject(&mut game, Action::SelectLibrary { card: noncreature });
    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    assert_remainder(
        &decline,
        p,
        vec![basic, nonlegend, noncreature, other, selected, another],
        outside,
    );

    select(&mut game, selected);
    assert!(
        game.observe(p.other())
            .objects
            .iter()
            .any(|object| { object.id == selected && object.zone == Zone::Exile })
    );
    assert_remainder(
        &game,
        p,
        vec![basic, nonlegend, noncreature, other, another],
        outside,
    );
    let free = |card| Action::AnnounceExileFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    game.state.players[p.index()].mana = [0; 6];
    reject(&mut game, free(unrelated));
    let mut combat = game.clone();
    combat.state.step = Step::BeginCombat;
    reject(&mut combat, free(selected));
    let mut expires = game.clone();
    pass_end_of_turn(&mut expires);
    assert!(!expires.has_exile_free_permission(p, selected));
    assert_eq!(expires.object_view(selected).zone, Zone::Exile);
    act(&mut game, free(selected));
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(selected));
}

fn assert_remainder(game: &Game, player: Player, mut cards: Vec<CardId>, next: CardId) {
    let library = &game.state.players[player.index()].library;
    let mut bottom = library[..cards.len()].to_vec();
    bottom.sort_unstable();
    cards.sort_unstable();
    assert_eq!(bottom, cards);
    assert_eq!(library.last(), Some(&next));
}

struct ClearEntryRedirect;

impl Drop for ClearEntryRedirect {
    fn drop(&mut self) {
        zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(None));
    }
}

#[test]
fn optional_entry_reveals_one_creature_and_grants_haste_to_the_exact_entrant() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &LOOK)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        let [
            outside,
            cheap,
            expensive,
            forest,
            other_creature,
            mountain,
            island,
        ] = [
            "Bear Cub",
            "Llanowar Elves",
            "Hill Giant",
            "Forest",
            "Grizzly Bears",
            "Mountain",
            "Island",
        ]
        .map(|name| put(&mut game, player, name, Zone::Library));
        let rest = vec![expensive, forest, other_creature, mountain, island];
        start(&mut game, player);
        assert!(game.observe(opponent).library_selection.is_none());
        let look = game.observe(player).library_selection.unwrap();
        assert_eq!(look.remaining.len(), 6);
        assert_eq!(
            look.candidates.iter().map(|r| r.card).collect::<Vec<_>>(),
            [other_creature, expensive, cheap]
        );
        reject(&mut game, Action::SelectLibrary { card: outside });
        reject(&mut game, Action::SelectLibrary { card: forest });

        let mut none = game.clone();
        act(&mut none, Action::FinishLibrarySelection);
        assert!(none.observe(opponent).zone_reveals.is_empty());
        let mut all = rest.clone();
        all.push(cheap);
        assert_remainder(&none, player, all, outside);

        let mut too_expensive = game.clone();
        select(&mut too_expensive, expensive);
        assert_eq!(too_expensive.state.pending, Pending::Priority);
        assert_eq!(too_expensive.object_view(expensive).zone, Zone::Hand);
        assert!(
            too_expensive
                .observe(opponent)
                .objects
                .iter()
                .any(|o| o.id == expensive)
        );

        select(&mut game, cheap);
        let observed = game.observe(opponent);
        let public = observed.library_selection.unwrap();
        assert_eq!(public.selected[0].id, cheap);
        assert!(public.remaining.is_empty() && public.candidates.is_empty());
        assert_eq!(
            observed.zone_reveals,
            [ZoneRevealView {
                card: named("Llanowar Elves"),
                owner: player,
                from: Zone::Library,
            }]
        );
        assert_eq!(game.object_view(cheap).zone, Zone::Library);

        let mut hand = game.clone();
        act(&mut hand, Action::ChooseOptional { accept: false });
        assert_eq!(hand.object_view(cheap).zone, Zone::Hand);
        assert_remainder(&hand, player, rest.clone(), outside);

        let accept = Action::ChooseOptional { accept: true };
        let mut redirected = game.clone();
        let original = redirected.object_ref(cheap);
        {
            let _clear = ClearEntryRedirect;
            zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(Some(original)));
            act(&mut redirected, accept.clone());
        }
        assert_eq!(redirected.object_view(cheap).zone, Zone::Hand);
        assert_eq!(
            redirected.object_ref(cheap).generation,
            original.generation + 2
        );
        assert!(
            !redirected
                .object_view(cheap)
                .keywords
                .contains(Keywords::HASTE)
        );
        assert_remainder(&redirected, player, rest.clone(), outside);

        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == accept)
            .unwrap();
        let saved = game.snapshot();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, accept.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, accept);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_remainder(&game, player, rest, outside);
        assert_eq!(game.state.rng, hand.state.rng);
        let entered = game.object_view(cheap);
        assert_eq!(entered.zone, Zone::Battlefield);
        assert!(entered.summoning_sick);
        assert!(entered.keywords.contains(Keywords::HASTE));

        pass_end_of_turn(&mut game);
        assert!(!game.object_view(cheap).keywords.contains(Keywords::HASTE));
    }
}

const ZONE_DEPLOY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchLibraryAndOrGraveyardToBattlefieldUpToX(
            SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::NonSubtype("Human")]),
        )],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn chosen_x_caps_a_search_of_selected_zones_without_adding_entry_counters() {
    let card = Card::from_name("Goldvein Hydra").unwrap();
    let _rules = fixture_rules::activate(&[(card, &ZONE_DEPLOY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, card, Zone::Hand);
    let public = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let private = put(&mut game, player, "Gingerbrute", Zone::Library);
    let human = put(&mut game, player, "Novice Inspector", Zone::Graveyard);
    let expensive = put(&mut game, player, "Hill Giant", Zone::Library);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let library_before = game.state.players[player.index()].library.clone();

    act(&mut game, Action::AnnounceCast { card: source });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.last().unwrap().x, Some(2));
    game.move_object(source, Zone::Graveyard);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let zones = |library, graveyard| Action::ChooseSearchZones { library, graveyard };
    reject(&mut game, zones(false, false));

    let mut graveyard = game.clone();
    act(&mut graveyard, zones(false, true));
    let view = graveyard.observe(player).zone_search.unwrap();
    assert_eq!((view.maximum_mana_value, view.counter_amount), (2, 0));
    reject(&mut graveyard, Action::FinishSearch);
    for card in [private, human, foreign] {
        reject(&mut graveyard, Action::ChooseSearch { card });
    }
    act(&mut graveyard, Action::ChooseSearch { card: public });
    act(&mut graveyard, Action::FinishSearch);
    assert_eq!(graveyard.object_view(public).zone, Zone::Battlefield);
    assert_eq!(graveyard.counter_count(public, CounterKind::PlusOne), 0);
    assert_eq!(
        graveyard.state.players[player.index()].library,
        library_before
    );

    let mut library = game.clone();
    act(&mut library, zones(true, false));
    assert!(
        library
            .observe(player.other())
            .zone_search
            .unwrap()
            .cards
            .is_none()
    );
    reject(&mut library, Action::ChooseSearch { card: expensive });
    reject(&mut library, Action::ChooseSearch { card: public });
    act(&mut library, Action::FinishSearch);
    assert_ne!(
        library.state.players[player.index()].library,
        library_before
    );
    assert_eq!(library.object_view(private).zone, Zone::Library);

    act(&mut game, zones(true, true));
    reject(&mut game, Action::FinishSearch);
    act(&mut game, Action::ChooseSearch { card: public });
    let choose_private = Action::ChooseSearch { card: private };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choose_private)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, choose_private.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, choose_private);
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(private).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(private, CounterKind::PlusOne), 0);
    assert_eq!(game.object_view(public).zone, Zone::Graveyard);
}

const TOP_MANA: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_FIRST_MAIN,
        targets: TargetPlan::NONE,
        program: &[Instruction::LookTopMayRevealForManaThenHand {
            minimum_colored_symbols: 3,
            amount: 3,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn private_top_card_reveal_funds_mana_of_that_cards_colors_before_moving_it() {
    use rustmage_core::cards::mana_symbols::colored_count;
    assert_eq!(colored_count("{U/R}{R/U}"), 2);
    assert_eq!(colored_count("{2/G}{B/P}{U/R}{C}{X}"), 3);

    let provider = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &TOP_MANA)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = spawn(&mut game, player, provider, Zone::Battlefield);
    let below = put(&mut game, player, "Island", Zone::Library);
    game.begin_step(Step::Main2);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);

    // There is no look until resolution. Before that, the library can change.
    let top = put(&mut game, player, "Dragonclaw Strike", Zone::Library);
    let looked = game.object_ref(top);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(
        game.observe(player).known_library_top[player.index()]
            .unwrap()
            .object,
        looked
    );
    assert!(game.observe(opponent).known_library_top[player.index()].is_none());
    assert!(game.observe(opponent).last_library_reveal.is_none());
    let saved = game.snapshot();
    let reveal = Action::ChooseOptional { accept: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == reveal)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, reveal);
    assert_eq!(game.snapshot(), indexed.snapshot());

    let seen = game.observe(opponent).last_library_reveal.unwrap().revealed;
    assert_eq!(
        (seen.object, seen.card),
        (RevealedLibraryCard::FACE_ONLY, game.object_view(top).card)
    );
    assert_eq!(
        game.observe(player)
            .last_library_reveal
            .unwrap()
            .revealed
            .object,
        looked
    );
    assert_eq!(game.object_view(top).zone, Zone::Library);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    reject(
        &mut game,
        Action::ChooseMana {
            production: [0, 0, 1, 1, 1, 0],
        },
    );
    let production = [0, 1, 0, 1, 1, 0];
    act(&mut game, Action::ChooseMana { production });
    assert_eq!(game.state.players[player.index()].mana, production);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(below).zone, Zone::Library);
    assert!(
        game.observe(opponent)
            .known_hand
            .contains(&game.object_ref(top))
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert!(
        game.state.mana_lots.as_ref().unwrap().pools[player.index()]
            .iter()
            .any(|lot| lot.quality.producer == Some(game.object_ref(source)))
    );

    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::ChooseOptional { accept: false });
    assert_eq!(indexed.object_view(top).zone, Zone::Hand);
    assert_eq!(indexed.state.players[player.index()].mana, [0; 6]);
    let hidden = indexed.observe(opponent);
    assert!(hidden.last_library_reveal.is_none());
    assert!(!hidden.known_hand.contains(&indexed.object_ref(top)));
}

#[test]
fn two_hybrid_glyphs_do_not_qualify_and_an_empty_library_does_not_draw() {
    let provider = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &TOP_MANA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    spawn(&mut game, player, provider, Zone::Battlefield);
    let mut empty = game.clone();
    for id in empty.state.players[player.index()].library.clone() {
        empty.move_object(id, Zone::Graveyard);
    }
    let two = put(&mut game, player, "Teach by Example", Zone::Library);
    for branch in [&mut game, &mut empty] {
        branch.begin_step(Step::Main1);
        branch.prepare_triggers();
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        assert_eq!(branch.state.pending, Pending::Priority);
        assert_eq!(branch.state.players[player.index()].mana, [0; 6]);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            0
        );
        assert!(branch.observe(player.other()).last_library_reveal.is_none());
    }
    assert_eq!(empty.outcome(), None);
    assert_eq!(game.object_view(two).zone, Zone::Hand);
}

const REVEAL_ALLIES_TO_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::Subtype("Ally"),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
                look: LibraryLook::Fixed(4),
                destination: LibraryPickDestination::Top,
                public: false,
                maximum_mana_value: None,
            }),
        ],
    ),
    ..CardRules::EMPTY
};

const REVEAL_BASIC_TO_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::BasicLand,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
            look: LibraryLook::Fixed(5),
            destination: LibraryPickDestination::Top,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};

#[test]
fn selected_library_reveals_keep_both_orders_private_and_restore_independently() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &REVEAL_ALLIES_TO_TOP)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let first = put(&mut game, player, "Tajuru Stalwart", Zone::Library);
    let second = put(&mut game, player, "Zada's Commando", Zone::Library);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    let original_order = game.state.players[player.index()].library.clone();

    start(&mut game, player);
    assert!(game.observe(opponent).library_selection.is_none());
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(
        declined.state.players[player.index()].library,
        original_order
    );
    assert!(declined.observe(opponent).zone_reveals.is_empty());

    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(opponent).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: land });
    let checkpoint = game.snapshot();
    let mut reversed = game.clone();
    let mut indexed = game.clone();
    act(&mut game, Action::SelectLibrary { card: first });
    let first_index = indexed
        .legal_action_space()
        .choices
        .iter()
        .position(|action| *action == Action::SelectLibrary { card: first })
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), first_index)
        .unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert!(game.observe(opponent).zone_reveals.is_empty());

    act(&mut game, Action::SelectLibrary { card: second });
    act(&mut reversed, Action::SelectLibrary { card: second });
    act(&mut reversed, Action::SelectLibrary { card: first });
    act(&mut game, Action::FinishLibrarySelection);
    act(&mut reversed, Action::FinishLibrarySelection);
    let revealed = game.observe(opponent).zone_reveals;
    assert_eq!(revealed, reversed.observe(opponent).zone_reveals);
    assert_eq!(revealed.len(), 2);
    for reference in [first, second] {
        assert!(revealed.iter().any(|event| {
            event.owner == player
                && event.from == Zone::Library
                && event.card == game.object_view(reference).card
        }));
    }
    assert!(game.observe(opponent).library_selection.is_none());

    act(&mut game, Action::OrderLibraryBottom { card: land });
    act(&mut reversed, Action::OrderLibraryBottom { card: bear });
    assert!(game.observe(opponent).library_selection.is_none());
    act(&mut game, Action::OrderLibraryBottom { card: bear });
    act(&mut reversed, Action::OrderLibraryBottom { card: land });
    for (branch, top, bottom) in [(&game, first, bear), (&reversed, second, land)] {
        let library = &branch.state.players[player.index()].library;
        assert_eq!(library.last(), Some(&top));
        assert_eq!(library.first(), Some(&bottom));
        assert!(branch.observe(opponent).known_library_top[player.index()].is_none());
    }

    game.restore(&checkpoint).unwrap();
    act(&mut game, Action::FinishLibrarySelection);
    assert!(game.observe(opponent).zone_reveals.is_empty());
    for card in [second, first, bear, land] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    assert_eq!(game.state.players[player.index()].library[0], land);
    assert_eq!(
        declined.state.players[player.index()].library,
        original_order
    );
}

#[test]
fn revealing_one_selected_basic_makes_only_that_library_top_public() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &REVEAL_BASIC_TO_TOP)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let basic = put(&mut game, player, "Swamp", Zone::Library);
    let nonbasic = put(&mut game, player, "Hallowed Fountain", Zone::Library);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Library);
    start(&mut game, player);
    let looked = game.observe(player).library_selection.unwrap();
    assert_eq!(looked.remaining.len(), 5);
    assert!(game.observe(opponent).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: other });
    reject(&mut game, Action::SelectLibrary { card: nonbasic });
    act(&mut game, Action::SelectLibrary { card: basic });
    act(&mut game, Action::FinishLibrarySelection);
    let revealed = game.observe(opponent).zone_reveals;
    assert_eq!(revealed.len(), 1);
    assert_eq!(revealed[0].card, Card::Swamp);
    for choice in looked.remaining.iter().filter(|object| object.id != basic) {
        act(&mut game, Action::OrderLibraryBottom { card: choice.id });
    }
    let top = game.observe(opponent).known_library_top[player.index()].unwrap();
    assert_eq!(top.card, Card::Swamp);
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&basic)
    );
}

const SEARCHED_KINDS: u16 = CREATURE_KIND | INSTANT_KIND | SORCERY_KIND;
const SEARCH_PAID_COLORS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchKindsAtMostManaValue {
                kinds: SEARCHED_KINDS,
                maximum: AmountValue::ColorsSpent,
                destination: SearchDestination::ExileAndRemember,
                reveal: false,
            },
            Instruction::CastRememberedExileFree,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn paid_colors_bound_a_private_creature_instant_or_sorcery_search_before_a_free_cast() {
    let _rules = fixture_rules::activate(&[(named("Foresee"), &SEARCH_PAID_COLORS)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let instant = put(&mut game, player, "Shock", Zone::Library);
    let sorcery = put(&mut game, player, "Rampant Growth", Zone::Library);
    let expensive = put(&mut game, player, "Divination", Zone::Library);
    let enchantment = put(&mut game, player, "Pacifism", Zone::Library);
    let land = put(&mut game, player, "Island", Zone::Library);
    let payment = [0, 2, 0, 0, 1, 1];
    game.state.players[player.index()].mana = payment;
    let source = put(&mut game, player, "Foresee", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: source });
    act(&mut game, Action::PayCosts { payment });
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let own = game.observe(player).search_choice.unwrap();
    assert_eq!(
        own.filter,
        SearchFilter::KindsManaValue {
            kinds: SEARCHED_KINDS,
            minimum: 0,
            maximum: 2,
        }
    );
    assert!(game.observe(opponent).search_choice.is_none());
    for card in [creature, instant, sorcery] {
        assert!(
            game.legal_actions()
                .contains(&Action::ChooseSearch { card })
        );
    }
    for card in [expensive, enchantment, land] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    let checkpoint = game.snapshot();
    let old_rng = game.state.rng;

    let mut missed = game.clone();
    act(&mut missed, Action::FinishSearch);
    assert_ne!(missed.state.rng, old_rng);
    assert!(missed.observe(player).resolution_free_casts.is_none());
    assert_eq!(missed.object_view(instant).zone, Zone::Library);

    act(&mut game, Action::ChooseSearch { card: instant });
    act(&mut game, Action::FinishSearch);
    assert_ne!(game.state.rng, old_rng);
    assert_eq!(game.object_view(instant).zone, Zone::Exile);
    assert!(
        game.observe(opponent)
            .objects
            .iter()
            .any(|object| object.id == instant)
    );
    let free = Action::CastExiledDuringResolution {
        object: game.object_ref(instant),
        face: CastFace::Normal,
    };
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(instant).zone, Zone::Exile);
    reject(&mut decline, free.clone());

    let mut indexed = game.clone();
    let index = indexed
        .legal_action_space()
        .choices
        .iter()
        .position(|action| action == &free)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, free);
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    act(&mut game, Action::PayCosts { payment: [0; 6] });
    let cast = game.state.stack.last().unwrap();
    assert_eq!(cast.cast.unwrap().method, CastMethod::Free);
    assert_eq!(cast.source.unwrap().id, instant);
    assert_eq!(
        game.observe(player)
            .resolution_free_casts
            .unwrap()
            .casts_remaining,
        Some(0)
    );
    assert_eq!(
        game.legal_actions(),
        [Action::Concede, Action::FinishResolutionCasts]
    );
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);

    game.restore(&checkpoint).unwrap();
    act(&mut game, Action::ChooseSearch { card: creature });
    act(&mut game, Action::FinishSearch);
    let choice = game.observe(player).resolution_free_casts.unwrap();
    assert_eq!(choice.remaining.len(), 1);
    assert_eq!(choice.remaining[0].card, creature);
    assert_eq!(game.object_view(instant).zone, Zone::Library);
}
