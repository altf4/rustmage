use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

const EXACT_CREATURE_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchDifferentNamesCreaturesAtChosenX(
            SearchSpec {
                filter: SearchFilter::Creature,
                maximum: 0,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            },
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const NAMED_MIXED_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchLibraryGraveyardDifferentNames(
            SearchSpec {
                filter: SearchFilter::AnyOf(&[
                    SearchFilter::Name("Forest"),
                    SearchFilter::Name("Hill Giant"),
                    SearchFilter::Name("Llanowar Elves"),
                ]),
                maximum: 3,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            },
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn chosen_x_search_requires_exact_creature_mana_value_and_distinct_names() {
    let search = Card::from_name("Silver Scrutiny").unwrap();
    let _rules = fixture_rules::activate(&[(search, &EXACT_CREATURE_SEARCH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, search, Zone::Hand);
    let [first, duplicate, second, low, high, noncreature] = [
        "Bear Cub",
        "Bear Cub",
        "Hydroid Krasis",
        "Moss Viper",
        "Hill Giant",
        "Negate",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    let begin = |game: &mut Game, x| {
        act(game, Action::AnnounceCast { card: spell });
        act(game, Action::ChooseX { value: x });
        pay(game);
        pass_pair(game);
    };
    let mut zero = game.clone();
    begin(&mut zero, 0);
    let rng = zero.state.rng.0;
    assert!(
        !zero
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::ChooseSearch { .. }))
    );
    act(&mut zero, Action::FinishSearch);
    assert_ne!(zero.state.rng.0, rng);
    assert!(zero.observe(player.other()).zone_reveals.is_empty());

    begin(&mut game, 2);
    for card in [low, high, noncreature] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: first });
    reject(&mut game, Action::ChooseSearch { card: duplicate });
    assert!(game.observe(player.other()).search_choice.is_none());
    assert!(game.observe(player.other()).zone_reveals.is_empty());
    act(&mut game, Action::ChooseSearch { card: second });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.object_view(duplicate).zone, Zone::Library);
}

#[test]
fn named_search_shares_roles_across_origins_and_requires_public_matches() {
    let search = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(search, &NAMED_MIXED_SEARCH)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, search, Zone::Hand);
    let library_forest = put(&mut game, player, "Forest", Zone::Library);
    let graveyard_forest = put(&mut game, player, "Forest", Zone::Graveyard);
    let wrong_name = put(&mut game, player, "Stomping Ground", Zone::Graveyard);
    let graveyard_witness = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let library_witness = put(&mut game, player, "Llanowar Elves", Zone::Library);
    let other_witness = put(&mut game, player.other(), "Llanowar Elves", Zone::Graveyard);
    let mut blocked = game.clone();
    put(
        &mut blocked,
        player.other(),
        "Ashiok, Dream Render",
        Zone::Battlefield,
    );
    for (branch, source) in [
        (&mut game, library_forest),
        (&mut blocked, graveyard_forest),
    ] {
        cast(branch, spell, None);
        pass_pair(branch);
        assert!(
            branch
                .observe(player)
                .search_choice
                .unwrap()
                .include_graveyard
        );
        reject(branch, Action::FinishSearch);
        for card in [wrong_name, other_witness] {
            reject(branch, Action::ChooseSearch { card });
        }
        act(branch, Action::ChooseSearch { card: source });
        let duplicate = if source == library_forest {
            graveyard_forest
        } else {
            library_forest
        };
        reject(branch, Action::ChooseSearch { card: duplicate });
        reject(branch, Action::FinishSearch);
        act(
            branch,
            Action::ChooseSearch {
                card: graveyard_witness,
            },
        );
        assert!(branch.observe(player.other()).search_choice.is_none());
        assert!(branch.observe(player.other()).zone_reveals.is_empty());
        let rng = branch.state.rng.0;
        act(branch, Action::FinishSearch);
        assert_ne!(branch.state.rng.0, rng);
        assert_eq!(branch.object_view(source).zone, Zone::Hand);
        assert_eq!(branch.object_view(graveyard_witness).zone, Zone::Hand);
        assert_eq!(branch.object_view(library_witness).zone, Zone::Library);
    }
}

const PLAYER_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Player {
    opponent_only: false,
}));
const FREE_EXILED_NONLAND_THIS_TURN: CardRules = CardRules {
    effect: Effect::Spell(
        PLAYER_TARGET,
        &[Instruction::ExileTargetLibraryUntilNonlandFreeThisTurn],
    ),
    ..CardRules::EMPTY
};
const EXILE_TWO_HAND_CARDS: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::OpponentExilesHandCards(2)]),
    ..CardRules::EMPTY
};

#[test]
fn opposing_library_prefix_grants_only_ordinary_timed_free_casting_to_its_controller() {
    let effect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &FREE_EXILED_NONLAND_THIS_TURN)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, effect, Zone::Hand);
    let response = put(&mut game, player, "Consider", Zone::Hand);
    let unrelated = put(&mut game, opponent, "Bear Cub", Zone::Exile);
    let hidden = put(&mut game, opponent, "Hill Giant", Zone::Library);
    let hit = put(&mut game, opponent, "Grizzly Bears", Zone::Library);
    let land = put(&mut game, opponent, "Forest", Zone::Library);
    cast(&mut game, spell, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(hit).zone, Zone::Exile);
    assert_eq!(game.object_view(hidden).zone, Zone::Library);
    assert!(
        game.observe(player)
            .objects
            .iter()
            .all(|object| object.id != hidden)
    );

    let free = |card| Action::AnnounceExileFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, free(unrelated));
    reject(&mut game, Action::PlayLand { card: land });
    let mut occupied = game.clone();
    cast(&mut occupied, response, None);
    reject(&mut occupied, free(hit));
    let mut expired = game.clone();
    let turn = expired.state.turn;
    for _ in 0..36 {
        if expired.state.turn != turn {
            break;
        }
        choose(&mut expired, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_ne!(expired.state.turn, turn);
    assert!(!expired.has_exile_free_permission(player, hit));

    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, free(hit));
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.payment, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(hit).zone, Zone::Battlefield);
    assert_eq!(game.object_view(hit).owner, opponent);
    assert_eq!(game.object_view(hit).controller, player);
}

#[test]
fn opposing_hand_exile_chooses_privately_then_moves_both_cards_together() {
    let effect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &EXILE_TWO_HAND_CARDS)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        for count in [0, 1, 3] {
            let mut game = scenario(player);
            let spell = spawn(&mut game, player, effect, Zone::Hand);
            let cards = ["Forest", "Hill Giant", "Shock"]
                .into_iter()
                .take(count)
                .map(|name| put(&mut game, opponent, name, Zone::Hand))
                .collect::<Vec<_>>();
            cast(&mut game, spell, None);
            pass_pair(&mut game);
            if cards.is_empty() {
                assert_eq!(game.state.pending, Pending::Priority);
                continue;
            }
            let view = game.observe(opponent).hand_choice.unwrap();
            assert_eq!(view.required, count.min(2));
            assert!(game.observe(player).hand_choice.is_none());
            let selection = |card| Action::ChooseHandCard {
                object: Some(game.object_ref(card)),
            };
            let first = selection(cards[0]);
            let second = cards.get(1).map(|&card| selection(card));
            reject(&mut game, Action::ChooseHandCard { object: None });
            act(&mut game, first.clone());
            if let Some(second) = second {
                assert_eq!(game.object_view(cards[0]).zone, Zone::Hand);
                assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
                assert_eq!(
                    game.observe(opponent).hand_choice.unwrap().selected.len(),
                    1
                );
                assert!(game.observe(player).hand_choice.is_none());
                reject(&mut game, first);
                act(&mut game, second);
                assert_eq!(game.object_view(cards[1]).zone, Zone::Exile);
                assert_eq!(game.object_view(cards[2]).zone, Zone::Hand);
            }
            assert_eq!(game.object_view(cards[0]).zone, Zone::Exile);
            assert_eq!(game.state.pending, Pending::Priority);
        }
    }
}

const SCRY_THEN_REVEAL: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Scry(3), Instruction::RevealTopGainManaValue],
    }],
    ..CardRules::EMPTY
};

#[test]
fn scry_reveals_one_new_top_in_place_and_gains_its_combined_printed_mana_value() {
    let card = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(card, &SCRY_THEN_REVEAL)]);
    let player = Player::P0;
    for (name, value) in [("Thrash // Threat", 6), ("Silver Scrutiny", 2)] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, card, Zone::Hand);
        let hidden = put(&mut game, player, "Opt", Zone::Library);
        let below = put(&mut game, player, "Forest", Zone::Library);
        let chosen = put(&mut game, player, name, Zone::Library);
        let first = put(&mut game, player, "Shock", Zone::Library);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        assert!(game.observe(player.other()).last_library_reveal.is_none());
        for (card, destination) in [
            (chosen, LibraryDestination::Top),
            (first, LibraryDestination::Bottom),
            (below, LibraryDestination::Bottom),
        ] {
            act(&mut game, Action::ArrangeLibrary { card, destination });
        }
        assert_eq!(game.object_view(chosen).zone, Zone::Library);
        assert_eq!(
            game.state.players[player.index()].library.last(),
            Some(&chosen)
        );
        let view = game.observe(player.other());
        let reveal = view.last_library_reveal.unwrap();
        assert_eq!(reveal.revealed.object, RevealedLibraryCard::FACE_ONLY);
        assert_eq!(reveal.revealed.card, game.object_view(chosen).card);
        assert_eq!(
            game.observe(player)
                .last_library_reveal
                .unwrap()
                .revealed
                .object,
            game.object_ref(chosen),
        );
        assert!(reveal.drawn.is_none());
        assert!(!view.objects.iter().any(|object| object.id == hidden));
        assert_eq!(game.state.players[player.index()].life, 20 + value);
        assert_eq!(game.state.players[player.other().index()].life, 20);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }

    let mut empty = scenario(player);
    let ids = empty.state.players[player.index()].library.clone();
    for &id in &ids {
        empty.move_object(id, Zone::Exile);
    }
    let spell = spawn(&mut empty, player, card, Zone::Hand);
    cast(&mut empty, spell, None);
    settle(&mut empty);
    assert!(empty.observe(player.other()).last_library_reveal.is_none());
    assert_eq!(empty.state.players[player.index()].life, 20);
}

const STACK_VALUE_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::DamageTargetSpellControllerItsManaValue],
    ),
    ..CardRules::EMPTY
};

#[test]
fn spell_damage_reads_the_exact_target_stack_face_x_and_controller_without_countering() {
    let damage = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(damage, &STACK_VALUE_DAMAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    for use_copy in [false, true] {
        let mut game = scenario(player);
        let x_spell = put(&mut game, player, "Silver Scrutiny", Zone::Hand);
        let reversal = put(&mut game, opponent, "Narset's Reversal", Zone::Hand);
        let source = spawn(&mut game, player, damage, Zone::Hand);
        let opposing_source = spawn(&mut game, opponent, damage, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: x_spell });
        act(&mut game, Action::ChooseX { value: 3 });
        pay(&mut game);
        let (damager, target, damage_to) = if use_copy {
            act(&mut game, Action::Pass);
            cast(&mut game, reversal, Some(Target::Spell(x_spell)));
            pass_pair(&mut game);
            let copy = game.state.stack.last().unwrap();
            assert!(copy.is_copy);
            assert_eq!(copy.mana_value(), 5);
            (source, Target::Stack(copy.id), opponent)
        } else {
            act(&mut game, Action::Pass);
            (opposing_source, Target::Spell(x_spell), player)
        };
        cast(&mut game, damager, Some(target));
        pass_pair(&mut game);
        assert_eq!(game.state.players[damage_to.index()].life, 15);
        assert_eq!(game.state.players[damage_to.other().index()].life, 20);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
    }
    let mut game = scenario(player);
    let split = put(&mut game, player, "Thrash // Threat", Zone::Hand);
    let source = spawn(&mut game, opponent, damage, Zone::Hand);
    act(
        &mut game,
        Action::AnnounceSplit {
            card: split,
            half: SplitHalf::Right,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, source, Some(Target::Spell(split)));
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].life, 16);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 4);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(player).count(), 1);
}

const COLLECT_KEYWORDS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantSourceKeywordsFromControlledCreatures(
            Keywords::FLYING
                .union(Keywords::DEATHTOUCH)
                .union(Keywords::VIGILANCE)
                .union(Keywords::HEXPROOF_ABILITIES),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn beginning_combat_snapshots_only_current_controlled_creatures_keywords() {
    let body = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(body, &COLLECT_KEYWORDS)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let source = spawn(&mut game, player, body, Zone::Battlefield);
    let flyer = put(&mut game, player, "Warden of Evos Isle", Zone::Battlefield);
    put(&mut game, player, "Moss Viper", Zone::Battlefield);
    put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    let bounce = put(&mut game, opponent, "Unsummon", Zone::Hand);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    game.state.players[opponent.index()].mana = [0, 1, 0, 0, 0, 0];
    let mut removed_before = game.clone();
    cast(&mut removed_before, bounce, Some(Target::Card(flyer)));
    settle(&mut removed_before);
    assert!(
        removed_before
            .keywords(source)
            .contains(Keywords::DEATHTOUCH)
    );
    assert!(!removed_before.keywords(source).contains(Keywords::FLYING));
    settle(&mut game);
    assert!(
        game.keywords(source)
            .contains(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    );
    assert!(!game.keywords(source).contains(Keywords::VIGILANCE));
    cast(&mut game, bounce, Some(Target::Card(flyer)));
    settle(&mut game);
    assert!(game.keywords(source).contains(Keywords::FLYING));
}

const PRIVATE_TOP_ENTRY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::LookTopMayPutCreatureOntoBattlefieldElseHand],
    ),
    ..CardRules::EMPTY
};

#[test]
fn private_top_creature_entry_uses_the_exact_looked_card_or_puts_it_in_hand() {
    struct Redirect;
    impl Drop for Redirect {
        fn drop(&mut self) {
            zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(None));
        }
    }

    let effect = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &PRIVATE_TOP_ENTRY)]);
    let player = Player::P1;
    let opponent = player.other();
    for (name, cage, accept, redirect, zone, known) in [
        ("Bear Cub", false, true, false, Zone::Battlefield, false),
        ("Bear Cub", false, true, true, Zone::Hand, true),
        ("Bear Cub", false, false, false, Zone::Hand, false),
        ("Bear Cub", true, false, false, Zone::Hand, false),
        ("Forest", false, false, false, Zone::Hand, false),
    ] {
        let mut game = scenario(player);
        if cage {
            put(&mut game, opponent, "Grafdigger's Cage", Zone::Battlefield);
        }
        let below = put(&mut game, player, "Llanowar Elves", Zone::Library);
        let top = put(&mut game, player, name, Zone::Library);
        let original = game.object_ref(top);
        let spell = spawn(&mut game, player, effect, Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        let looked = game.observe(player).library_selection.unwrap();
        assert_eq!(looked.remaining[0].reference, original);
        assert!(game.observe(opponent).library_selection.is_none());
        assert!(game.observe(opponent).last_library_reveal.is_none());
        reject(&mut game, Action::SelectLibrary { card: below });
        let choose_top = Action::SelectLibrary { card: top };
        if accept {
            act(&mut game, choose_top);
            assert_eq!(game.object_ref(top), original);
            assert!(game.observe(opponent).library_selection.is_none());
        } else if cage || name == "Forest" {
            reject(&mut game, choose_top);
        }
        let _redirect = Redirect;
        if redirect {
            zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(Some(original)));
        }
        act(&mut game, Action::FinishLibrarySelection);
        assert_eq!(game.object_view(top).zone, zone);
        assert_eq!(game.object_view(below).zone, Zone::Library);
        assert_ne!(game.object_ref(top), original);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        assert_eq!(
            game.observe(opponent)
                .known_hand
                .contains(&game.object_ref(top)),
            known
        );
    }
}

const HUNTER_KEYWORDS: Keywords = Keywords::VIGILANCE.union(Keywords::DEATHTOUCH);
const COUNTER_WITNESS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::AnyCreatureHasCounter(CounterKind::MinusOne),
            keywords: HUNTER_KEYWORDS,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn counter_condition_uses_creatures_from_both_seats_and_live_type_and_cancellation() {
    let source = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(source, &COUNTER_WITNESS)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hero = spawn(&mut game, player, source, Zone::Battlefield);
    let artifact = put(&mut game, opponent, "Prophetic Prism", Zone::Battlefield);
    game.add_counter(artifact, CounterKind::MinusOne, 1);
    assert!(!game.keywords(hero).intersects(HUNTER_KEYWORDS));

    let glyph = put(&mut game, player, "Zoetic Glyph", Zone::Hand);
    let disperse = put(&mut game, player, "Disperse", Zone::Hand);
    cast(&mut game, glyph, Some(Target::Card(artifact)));
    settle(&mut game);
    assert!(game.keywords(hero).contains(HUNTER_KEYWORDS));
    cast(&mut game, disperse, Some(Target::Card(glyph)));
    settle(&mut game);
    assert_eq!(game.counter_count(artifact, CounterKind::MinusOne), 1);
    assert!(!game.keywords(hero).intersects(HUNTER_KEYWORDS));

    let cub = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.add_counter(cub, CounterKind::MinusOne, 1);
    assert!(game.keywords(hero).contains(HUNTER_KEYWORDS));
    let veil = put(&mut game, player, "Snakeskin Veil", Zone::Hand);
    cast(&mut game, veil, Some(Target::Card(cub)));
    settle(&mut game);
    assert_eq!(game.counter_count(cub, CounterKind::MinusOne), 0);
    assert_eq!(game.counter_count(cub, CounterKind::PlusOne), 0);
    assert!(!game.keywords(hero).intersects(HUNTER_KEYWORDS));
}

#[test]
fn counter_witness_scan_is_shared_by_a_board_observation_and_a_standalone_query() {
    let source = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(source, &COUNTER_WITNESS)]);
    let player = Player::P0;
    for width in [8, 64] {
        let mut game = scenario(player);
        let sources = (0..width)
            .map(|index| {
                let owner = if index % 2 == 0 {
                    player
                } else {
                    player.other()
                };
                spawn(&mut game, owner, source, Zone::Battlefield)
            })
            .collect::<Vec<_>>();
        let witness = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.add_counter(witness, CounterKind::MinusOne, 1);
        let arena = game.state.objects.len();

        Game::take_creature_counter_presence_rows();
        let view = game.observe(player);
        assert_eq!(
            view.objects
                .iter()
                .filter(|view| view.card == source && view.keywords.contains(HUNTER_KEYWORDS))
                .count(),
            width,
        );
        assert_eq!(Game::take_creature_counter_presence_rows(), arena);

        let query = game.characteristic_query();
        for id in sources {
            assert!(query.keywords(id).contains(HUNTER_KEYWORDS));
        }
        assert_eq!(Game::take_creature_counter_presence_rows(), arena);
    }
}

#[test]
fn keyword_snapshot_preserves_printed_qualified_hexproof_and_ability_loss() {
    let body = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(body, &COLLECT_KEYWORDS)]);
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let source = spawn(&mut game, player, body, Zone::Battlefield);
    let knight = put(&mut game, player, "Knight of Grace", Zone::Battlefield);
    put(&mut game, opponent, "Savannah Lions", Zone::Battlefield);
    let witness = put(&mut game, opponent, "Witness Protection", Zone::Hand);
    let black = put(&mut game, opponent, "Disfigure", Zone::Hand);
    let blue = put(&mut game, opponent, "Unsummon", Zone::Hand);

    let mut suppressed = game.clone();
    cast(&mut suppressed, witness, Some(Target::Card(knight)));
    settle(&mut suppressed);
    for branch in [&mut game, &mut suppressed] {
        branch.begin_step(Step::BeginCombat);
        branch.prepare_triggers();
        settle(branch);
        branch.state.players[opponent.index()].mana = [0, 2, 2, 0, 0, 0];
        assert!(!branch.keywords(source).contains(Keywords::HEXPROOF));
    }

    assert!(
        game.keywords(source)
            .contains(Keywords::hexproof_from_color(ChoiceColor::Black))
    );
    assert!(
        !suppressed
            .keywords(source)
            .intersects(Keywords::HEXPROOF_ABILITIES)
    );
    let target = Action::ChooseTarget {
        target: Target::Card(source),
    };
    let mut black_child = game.clone();
    act(&mut black_child, Action::AnnounceCast { card: black });
    reject(&mut black_child, target.clone());
    act(&mut game, Action::AnnounceCast { card: blue });
    act(&mut game, target.clone());
    act(&mut suppressed, Action::AnnounceCast { card: black });
    act(&mut suppressed, target);
}

#[test]
fn opposing_prefix_stops_at_prevention_and_only_grants_an_actually_exiled_nonland() {
    struct Replacements;
    impl Drop for Replacements {
        fn drop(&mut self) {
            zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|slot| slot.set(None));
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
        }
    }

    let effect = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(effect, &FREE_EXILED_NONLAND_THIS_TURN)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, effect, Zone::Hand);
    let hidden = put(&mut game, opponent, "Shock", Zone::Library);
    let modal = put(&mut game, opponent, "Bala Ged Recovery", Zone::Library);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Library);
    let land = put(&mut game, opponent, "Forest", Zone::Library);
    let original = game.object_ref(creature);
    let free = Action::AnnounceExileFree {
        card: modal,
        face: CastFace::Normal,
        flash_surcharge: false,
    };

    cast(&mut game, spell, Some(Target::Player(opponent)));
    let mut prevented = game.clone();
    {
        let _replacement = Replacements;
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(Some(original)));
        pass_pair(&mut prevented);
        assert_eq!(prevented.object_view(land).zone, Zone::Exile);
        assert_eq!(prevented.object_view(creature).zone, Zone::Library);
        assert_eq!(prevented.object_ref(creature), original);
        assert_eq!(prevented.object_view(modal).zone, Zone::Library);
        reject(&mut prevented, free.clone());
    }
    {
        let _replacement = Replacements;
        zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|slot| slot.set(Some(original)));
        pass_pair(&mut game);
    }
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(modal).zone, Zone::Exile);
    assert_eq!(game.object_view(hidden).zone, Zone::Library);
    assert!(
        game.observe(player)
            .objects
            .iter()
            .all(|object| object.id != hidden)
    );
    reject(&mut game, Action::PlayLandBack { card: modal });
    act(&mut game, free);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(spell),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert_eq!(game.object_view(modal).zone, Zone::Graveyard);
}

#[test]
fn a_resolving_spell_grants_keyword_and_combat_trigger_to_the_same_current_creatures() {
    const COHORT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::BoostControlledPermanentsAndGrantTrigger {
                filter: ControlledPermanentFilter {
                    all_kinds: 1,
                    ..ControlledPermanentFilter::ANY
                },
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::TRAMPLE,
                trigger: 0,
            }],
        ),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SourceCombatDamageToPlayer),
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let player = Player::P0;
    let definition = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &COHORT)]);
    let mut game = scenario(player);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player, definition, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let grants = game.observe(player).temporary_abilities;
    assert_eq!(grants.len(), 2);
    for id in [first, second] {
        assert!(
            grants
                .iter()
                .any(|grant| grant.recipient == game.object_ref(id))
        );
        assert!(game.keywords(id).contains(Keywords::TRAMPLE));
    }
    for id in [opponent, late] {
        assert!(!game.keywords(id).contains(Keywords::TRAMPLE));
        assert!(
            !grants
                .iter()
                .any(|grant| grant.recipient == game.object_ref(id))
        );
    }
}

const UNTAP_CREATURES_AND_LANDS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            },
            TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 2,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: 2,
            },
        ]),
        &[Instruction::UntapAllTargets],
    ),
    ..CardRules::EMPTY
};

#[test]
fn two_untap_target_groups_only_attempt_one_untap_of_an_animated_land() {
    let fixture = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &UNTAP_CREATURES_AND_LANDS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let nissa = put(
        &mut game,
        player,
        "Nissa, Who Shakes the World",
        Zone::Battlefield,
    );
    let animated = put(&mut game, player, "Forest", Zone::Battlefield);
    let ordinary = put(&mut game, player, "Plains", Zone::Battlefield);
    let untap = spawn(&mut game, player, fixture, Zone::Hand);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: nissa,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(animated),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.is_creature(animated));
    for card in [animated, ordinary] {
        act(&mut game, Action::TapMana { card });
    }
    for stuns in [1, 2] {
        let mut branch = game.clone();
        branch.add_counter(animated, CounterKind::Stun, stuns);
        act(&mut branch, Action::AnnounceCast { card: untap });
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(animated),
            },
        );
        act(&mut branch, Action::FinishTargets);
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(animated),
            },
        );
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(ordinary),
            },
        );
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.counter_count(animated, CounterKind::Stun), stuns - 1);
        assert!(branch.object_view(animated).tapped);
        assert!(!branch.object_view(ordinary).tapped);
    }
}
