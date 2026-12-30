//! Committed cast origins, per-turn casting limits, and exact zone cost increases.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, ModalMaterialCost};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const SUBTYPE_FLASH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::FlashWhileControlSubtype("Desert")),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const AS_THOUGH_FLASH: CardRules = CardRules {
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::ControlSubtype("Desert")),
        ..CardExtras::EMPTY
    },
    ..SUBTYPE_FLASH
};

#[test]
fn conditional_flash_and_as_though_timing_use_the_same_live_subtype_condition() {
    for (has_flash, rules) in [(true, &SUBTYPE_FLASH), (false, &AS_THOUGH_FLASH)] {
        let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        let player = Player::P0;
        let mut game = scenario(player);
        game.state.active = player.other();
        game.state.step = Step::Upkeep;
        let spell = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        reject(&mut game, Action::AnnounceCast { card: spell });
        let desert = put(&mut game, player, "Bristling Backwoods", Zone::Battlefield);
        cast(&mut game, spell, None);
        assert_eq!(game.keywords(spell).contains(Keywords::FLASH), has_flash);
        game.move_object(desert, Zone::Graveyard);
        assert!(!game.keywords(spell).contains(Keywords::FLASH));
        settle(&mut game);
        assert!(game.on_battlefield(spell));
    }
}

const HAND_HISTORY: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::NoSpellCastFromOwnHandThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    }],
    ..CardRules::EMPTY
};

const NONCREATURE_HISTORY: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::SourceNoncreature,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::NoSpellCastFromOwnHandThisTurn,
                event: &TriggerCondition::YOUR_END_STEP,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Spirit"]),
                base: Some((3, 3)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::Permanent,
            },
        )],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Construct"]),
                base: Some((2, 2)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const CAST_LIMIT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellCastLimit(1)],
    }],
    ..CardRules::EMPTY
};

const ORIGIN_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentGraveyardOrExileSpellTax(2)],
    }],
    ..CardRules::EMPTY
};

fn fixture_card() -> Card {
    Card::from_name("Short Bow").unwrap()
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn own_hand_history_ignores_lands_plotting_and_exile_casts_and_rechecks() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &HAND_HISTORY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Short Bow", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let coyote = put(&mut game, player, "Cunning Coyote", Zone::Hand);
        act(&mut game, Action::AnnouncePlot { card: coyote });
        choose(&mut game, |action| matches!(action, Action::PayPlot { .. }));
        let exile = put(&mut game, player, "Shock", Zone::Exile);
        game.grant_exile_play_permission(player, game.object_ref(exile), false);
        act(&mut game, Action::AnnounceExile { card: exile });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        finish_targets(&mut game);
        pay(&mut game);
        settle(&mut game);
        let facts = game.observe(player).turn_facts.unwrap()[player.index()];
        assert!(facts.played_from_outside_own_hand);
        assert!(!facts.cast_spell_from_own_hand);

        let hand = put(&mut game, player, "Shock", Zone::Hand);
        game.begin_step(Step::End);
        game.give_priority();
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        let mut response = game.clone();
        cast(&mut response, hand, Some(Target::Player(player.other())));
        settle(&mut response);
        assert_eq!(response.state.players[player.index()].life, 20);
        assert!(
            response.observe(player).turn_facts.unwrap()[player.index()].cast_spell_from_own_hand
        );

        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 23);
    }
}

#[test]
fn noncreature_condition_uses_current_type_at_trigger_and_resolution() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &NONCREATURE_HISTORY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let animate = |game: &mut Game| {
        choose(
            game,
            |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == source),
        );
        settle(game);
    };
    let start_end_step = |game: &mut Game| {
        game.begin_step(Step::End);
        game.give_priority();
        game.prepare_triggers();
    };

    let mut animated_before = game.clone();
    animate(&mut animated_before);
    start_end_step(&mut animated_before);
    assert!(animated_before.state.stack.is_empty());
    assert_eq!(animated_before.object_view(source).power, 2);

    start_end_step(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    let mut animated_in_response = game.clone();
    animate(&mut animated_in_response);
    let response = animated_in_response.object_view(source);
    assert_eq!((response.power, response.toughness), (2, 2));
    assert!(!response.keywords.contains(Keywords::FLYING));

    settle(&mut game);
    let resolved = game.object_view(source);
    assert_eq!((resolved.power, resolved.toughness), (3, 3));
    assert!(resolved.keywords.contains(Keywords::FLYING));
}

#[test]
fn per_player_cast_limit_counts_a_countered_spell_before_the_provider_entered() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &CAST_LIMIT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Shock", Zone::Hand);
    let negate = put(&mut game, player.other(), "Negate", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(player.other())));
    if game.actor() != Some(player.other()) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, negate, Some(Target::Spell(first)));
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);

    let provider = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let second = put(&mut game, player, "Shock", Zone::Hand);
    let plotted = put(&mut game, player, "Cunning Coyote", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: second });
    act(&mut game, Action::AnnouncePlot { card: plotted });
    choose(&mut game, |action| matches!(action, Action::PayPlot { .. }));
    assert_eq!(game.object_view(plotted).zone, Zone::Exile);

    let opponent_second = put(&mut game, player.other(), "Shock", Zone::Hand);
    let mountain = put(&mut game, player.other(), "Mountain", Zone::Battlefield);
    let mut off_turn = game.clone();
    act(&mut off_turn, Action::Pass);
    reject(
        &mut off_turn,
        Action::AnnounceCast {
            card: opponent_second,
        },
    );
    off_turn.move_object(provider, Zone::Graveyard);
    act(&mut off_turn, Action::TapMana { card: mountain });
    cast(&mut off_turn, opponent_second, Some(Target::Player(player)));
    settle(&mut off_turn);
    assert_eq!(off_turn.state.players[player.index()].life, 18);

    game.begin_step(Step::End);
    let turn = game.state.turn;
    for _ in 0..12 {
        if game.state.turn > turn {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert!(game.state.turn > turn);
    if game.actor() != Some(player.other()) {
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::TapMana { card: mountain });
    cast(&mut game, opponent_second, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
}

#[test]
fn opposing_graveyard_and_exile_casts_pay_generic_tax_from_their_exact_origin() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &ORIGIN_TAX)]);
    for player in [Player::P0, Player::P1] {
        for zone in [Zone::Graveyard, Zone::Exile] {
            let mut game = scenario(player);
            let provider = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
            let creature = put(&mut game, player, "Grizzly Bears", zone);
            let object = game.object_ref(creature);
            let announce = if zone == Zone::Graveyard {
                game.grant_graveyard_permission(player, object, GraveyardCastKind::Cast);
                Action::AnnounceCast { card: creature }
            } else {
                game.grant_exile_play_permission(player, object, false);
                Action::AnnounceExile { card: creature }
            };

            game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
            reject(&mut game, announce.clone());
            let mut without_provider = game.clone();
            without_provider.move_object(provider, Zone::Graveyard);
            act(&mut without_provider, announce.clone());
            pay(&mut without_provider);
            settle(&mut without_provider);
            assert_eq!(
                without_provider.object_view(creature).zone,
                Zone::Battlefield
            );

            game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 3];
            act(&mut game, announce);
            pay(&mut game);
            assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            assert_eq!(game.state.stack[0].cast.unwrap().origin, zone);
            settle(&mut game);
            assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn plotted_spree_needs_both_mode_mana_and_the_exile_tax() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &ORIGIN_TAX)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let spell = put(&mut game, player, "Explosive Derailment", Zone::Exile);
    game.remember_plotted(player, game.object_ref(spell));
    game.state.turn += 1;
    let announce = Action::AnnouncePlotted { card: spell };

    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut game, announce.clone());
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 4];
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == announce)
        .unwrap();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, announce.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    reject(&mut game, Action::ChooseMode { mode: 2 });
    for branch in [&mut game, &mut indexed] {
        act(branch, Action::ChooseMode { mode: 0 });
        act(
            branch,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        finish_targets(branch);
        pay(branch);
        assert_eq!(branch.state.players[player.index()].mana, [0; 6]);
        settle(branch);
    }
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    indexed.restore(&checkpoint).unwrap();
    assert!(indexed.legal_actions().contains(&announce));
}

const WIZARD_CAST_LIMIT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellCastLimitExceptCreatureType {
            maximum: std::num::NonZeroU64::MIN,
            subtype: "Wizard",
        }],
    }],
    ..CardRules::EMPTY
};

const WIZARD_TYPE_PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::ChosenCreatureSubtypeAcrossZones],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const WIZARD_ENTRY_RULE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CreaturesEnterTappedExceptSubtype(
            "Wizard",
        )],
    }],
    ..CardRules::EMPTY
};

const KITHKIN_TOKEN: Card = Card::from_catalogue_id(5306);
const KITHKIN_FACTORY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(KITHKIN_TOKEN, 1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn subtype_exclusion_uses_committed_faces_before_the_provider_enters() {
    let _rules = fixture_rules::activate(&[(fixture_card(), &WIZARD_CAST_LIMIT)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Frolicking Familiar", Zone::Hand);
    act(&mut game, Action::AnnounceAdventure { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    finish_targets(&mut game);
    pay(&mut game);

    let mut countered = game.clone();
    let negate = put(&mut countered, p.other(), "Negate", Zone::Hand);
    if countered.actor() != Some(p.other()) {
        act(&mut countered, Action::Pass);
    }
    cast(&mut countered, negate, Some(Target::Spell(spell)));
    settle(&mut countered);
    assert_eq!(countered.object_view(spell).zone, Zone::Graveyard);
    put(&mut countered, p, "Short Bow", Zone::Battlefield);
    let later = put(&mut countered, p, "Opt", Zone::Hand);
    reject(&mut countered, Action::AnnounceCast { card: later });

    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    let provider = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    let second_adventure = put(&mut game, p, "Frolicking Familiar", Zone::Hand);
    reject(
        &mut game,
        Action::AnnounceAdventure {
            card: second_adventure,
        },
    );
    act(&mut game, Action::AnnounceExile { card: spell });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);

    let forbidden = put(&mut game, p, "Divination", Zone::Hand);
    let announce = Action::AnnounceCast { card: forbidden };
    reject(&mut game, announce);
    assert!(!game.legal_actions().iter().any(|a| {
        matches!(a, Action::Cast { card, .. } | Action::BeginCast { card, .. } if *card == forbidden)
    }));
    let mut released = game.clone();
    released.move_object(provider, Zone::Graveyard);
    cast(&mut released, forbidden, None);
    settle(&mut released);
    assert_eq!(released.object_view(forbidden).zone, Zone::Graveyard);
    assert_eq!(game.object_view(forbidden).zone, Zone::Hand);
}

#[test]
fn subtype_exclusion_retains_cast_time_grants_and_checks_new_proposals_live() {
    let type_provider = Card::from_name("Mazemind Tome").unwrap();
    let _rules = fixture_rules::activate(&[
        (fixture_card(), &WIZARD_CAST_LIMIT),
        (type_provider, &WIZARD_TYPE_PROVIDER),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let provider = put(&mut game, p, "Mazemind Tome", Zone::Battlefield);
    let wizard = EntryChoiceValue::CreatureType(CreatureType::from_name("Wizard").unwrap());
    let reference = game.object_ref(provider);
    game.set_entry_value(reference, wizard);
    let earlier = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, earlier, None);
    settle(&mut game);
    assert!(game.has_subtype(earlier, "Wizard"));
    game.move_object(provider, Zone::Graveyard);
    assert!(!game.has_subtype(earlier, "Wizard"));

    put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    let first_nonwizard = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, first_nonwizard, None);
    settle(&mut game);
    let later = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: later });

    let another_provider = put(&mut game, p, "Mazemind Tome", Zone::Battlefield);
    let reference = game.object_ref(another_provider);
    game.set_entry_value(reference, wizard);
    cast(&mut game, later, None);
    settle(&mut game);
    assert!(game.has_subtype(later, "Wizard"));
    assert_eq!(game.object_view(later).zone, Zone::Battlefield);
}

#[test]
fn subtype_exclusion_agrees_for_live_projected_and_token_entries() {
    let type_provider = Card::from_name("Mazemind Tome").unwrap();
    let _rules = fixture_rules::activate(&[
        (fixture_card(), &WIZARD_ENTRY_RULE),
        (type_provider, &WIZARD_TYPE_PROVIDER),
        (Card::Divination, &KITHKIN_FACTORY),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        put(&mut game, Player::P0, "Short Bow", Zone::Battlefield);
        for (name, extra_type, tapped) in [
            ("Grizzly Bears", false, true),
            ("Frolicking Familiar", false, false),
            ("Grizzly Bears", true, false),
        ] {
            let provider = extra_type.then(|| {
                let card = put(&mut game, p, "Mazemind Tome", Zone::Battlefield);
                let object = game.object_ref(card);
                game.set_entry_value(
                    object,
                    EntryChoiceValue::CreatureType(CreatureType::from_name("Wizard").unwrap()),
                );
                card
            });
            let card = put(&mut game, p, name, Zone::Hand);
            let movement = game.entry_move(card, Zone::Battlefield, false);
            let goal = FundingGoal {
                actor: p,
                required: [0; 6],
                generic: 0,
                reserve: None,
                source: None,
            };
            let mut world = FundingState::from_game(&game, &goal);
            world.prepare_entry_projection();
            assert!(world.after_entries(vec![movement], &[], &mut |next| {
                assert_eq!(next.object(card).zone, Zone::Battlefield);
                assert_eq!(next.object(card).tapped, tapped);
                true
            }));
            cast(&mut game, card, None);
            settle(&mut game);
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
            assert_eq!(game.object_view(card).tapped, tapped);
            if let Some(provider) = provider {
                game.move_object(provider, Zone::Graveyard);
            }
        }

        let factory = put(&mut game, p, "Divination", Zone::Hand);
        cast(&mut game, factory, None);
        settle(&mut game);
        let entrant = game
            .state
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.card == KITHKIN_TOKEN && object.zone == Zone::Battlefield)
            .map(|(id, _)| game.object_view(id as CardId))
            .expect("created token");
        assert!(entrant.tapped);
    }
}

const DISCARD_FOR_EXTRA_MODES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "First mode",
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        },
        SpellMode {
            text: "Two modes",
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        },
        SpellMode {
            text: "Three modes",
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 3)],
        },
    ]),
    mode_counts: Some(&[1, 2, 3]),
    mode_material_cost: Some(ModalMaterialCost::DiscardCard),
    ..CardRules::EMPTY
};

#[test]
fn modal_materials_charge_each_extra_mode_and_allow_one_without_a_donor() {
    let card = Card::from_name("Feed the Swarm").unwrap();
    let _rules = fixture_rules::activate(&[(card, &DISCARD_FOR_EXTRA_MODES)]);
    let player = Player::P1;
    let opponent = player.other();
    for donors in 0..=2 {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let spell = put(&mut game, player, "Feed the Swarm", Zone::Hand);
        let foreign = put(&mut game, opponent, "Forest", Zone::Hand);
        let cards: Vec<_> = (0..donors)
            .map(|_| put(&mut game, player, "Forest", Zone::Hand))
            .collect();
        for _ in 0..2 {
            put(&mut game, player, "Swamp", Zone::Battlefield);
        }
        act(&mut game, Action::AnnounceCast { card: spell });
        for mode in donors + 1..3 {
            reject(&mut game, Action::ChooseMode { mode });
        }
        act(&mut game, Action::ChooseMode { mode: donors });
        for _ in 0..8 {
            if matches!(game.state.pending, Pending::AdditionalCost { .. })
                || game.state.announcing.is_none()
            {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::PayCosts { .. }
                        | Action::ChooseCastCost { .. }
                        | Action::BeginOrderedCosts
                        | Action::TapMana { .. }
                )
            });
        }
        for &id in &cards {
            assert!(game.observe(opponent).additional_cost.is_none());
            let invalid = Action::ChooseAdditionalCost {
                object: game.object_ref(foreign),
            };
            reject(&mut game, invalid);
            let selected = Action::ChooseAdditionalCost {
                object: game.object_ref(id),
            };
            let mut indexed = game.clone();
            let index = game
                .legal_actions()
                .iter()
                .position(|action| *action == selected)
                .unwrap();
            indexed.apply_index(player, game.revision(), index).unwrap();
            act(&mut game, selected.clone());
            assert_eq!(game.snapshot(), indexed.snapshot());
            reject(&mut game, selected);
        }
        for _ in 0..8 {
            if game.state.announcing.is_none() {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::PayCosts { .. }
                        | Action::ChooseCastCost { .. }
                        | Action::BeginOrderedCosts
                        | Action::TapMana { .. }
                )
            });
        }
        assert!(game.state.announcing.is_none());
        assert!(
            cards
                .iter()
                .all(|&id| game.object_view(id).zone == Zone::Graveyard)
        );
        assert_eq!(game.object_view(foreign).zone, Zone::Hand);
        settle(&mut game);
        assert_eq!(
            game.state.players[opponent.index()].life,
            19 - i128::from(donors)
        );
    }
}

const TAP_FOR_EXTRA_MODES: CardRules = CardRules {
    mode_material_cost: Some(ModalMaterialCost::TapPermanent(SacrificeFilter::CREATURE)),
    ..DISCARD_FOR_EXTRA_MODES
};

#[test]
fn modal_tap_costs_preserve_mana_producers_and_use_distinct_untapped_creatures() {
    let card = Card::from_name("Make a Stand").unwrap();
    let _rules = fixture_rules::activate(&[(card, &TAP_FOR_EXTRA_MODES)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let spell = put(&mut game, player, "Make a Stand", Zone::Hand);
    for _ in 0..2 {
        put(&mut game, player, "Plains", Zone::Battlefield);
    }
    let producer = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    game.state.objects[producer as usize].summoning_sick = false;
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[first as usize].summoning_sick = true;
    let tapped = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    let other_player = put(&mut game, opponent, "Savannah Lions", Zone::Battlefield);

    let mut short = game.clone();
    act(&mut short, Action::AnnounceCast { card: spell });
    reject(&mut short, Action::ChooseMode { mode: 2 });
    assert!(
        short
            .legal_actions()
            .contains(&Action::ChooseMode { mode: 1 })
    );

    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.state.objects[second as usize].summoning_sick = true;
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 2 });
    assert!(game.observe(player).payment_request.is_some());
    let mut replay = game.clone();
    let attempt = game.attempt_view(player).unwrap().attempt_id;
    let result = game
        .auto_pay_mana(player, game.revision(), attempt, &AutoTapOptions::default())
        .unwrap();
    assert_eq!(result.status, AutoTapStatus::Paid);
    assert!(game.object_view(producer).tapped);
    assert!(!game.object_view(first).tapped);
    assert!(!game.object_view(second).tapped);
    for action in result.actions {
        act(&mut replay, action);
    }
    assert_eq!(game.snapshot(), replay.snapshot());
    assert!(matches!(game.state.pending, Pending::CastCosts { .. }));
    choose(&mut game, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });

    let payment = |game: &Game, id| Action::ChooseAdditionalCost {
        object: game.object_ref(id),
    };
    for id in [producer, tapped, other_player] {
        let invalid = payment(&game, id);
        reject(&mut game, invalid);
    }
    let one = payment(&game, first);
    act(&mut game, one.clone());
    reject(&mut game, one);
    let two = payment(&game, second);
    act(&mut game, two);
    assert!(game.object_view(first).tapped);
    assert!(game.object_view(second).tapped);
    assert!(!game.object_view(other_player).tapped);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 17);
}
