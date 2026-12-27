//! Guilds of Ravnica mechanics exercised with typed rules fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const DRAW_LOOK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceDrawWithTopThreeChooseHandRestGraveyard],
    }],
    ..CardRules::EMPTY
};

const DRAW_WITH_FOLLOWUP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DrawThenDiscardIfDrew {
            amount: AmountValue::ControllerHandDeficit(2),
            discard: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn mandatory_draw_look_keeps_each_cohort_private_and_skips_actual_draw_followups() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &DRAW_LOOK), (opt, &DRAW_WITH_FOLLOWUP)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, giant, Zone::Battlefield);
        let spell = spawn(&mut game, player, opt, Zone::Hand);
        let cards = ["Plains", "Island", "Shock", "Mountain", "Swamp", "Bear Cub"]
            .map(|name| put(&mut game, player, name, Zone::Library));
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        let pick = Action::SelectLibrary { card: cards[4] };
        let first = game.observe(player).library_selection.unwrap();
        assert_eq!(
            first.candidates,
            [cards[5], cards[4], cards[3]].map(|card| game.object_ref(card))
        );
        assert!(game.observe(player.other()).library_selection.is_none());
        assert_eq!((first.minimum, first.maximum), (1, 1));
        assert_eq!(first.remainder, "graveyard");
        assert!(
            !game
                .legal_actions()
                .contains(&Action::FinishLibrarySelection)
        );
        let start = game.snapshot();
        assert!(game.apply(player.other(), pick.clone()).is_err());
        assert!(
            game.apply(player, Action::SelectLibrary { card: cards[2] })
                .is_err()
        );
        assert_eq!(game.snapshot(), start);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &pick)
            .unwrap();
        act(&mut game, pick.clone());
        let second = game.snapshot();
        game.restore(&start).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(game.snapshot(), second);

        let choice = game.observe(player).library_selection.unwrap();
        assert_eq!(
            choice.candidates,
            [cards[2], cards[1], cards[0]].map(|card| game.object_ref(card))
        );
        assert!(game.apply(player, pick).is_err());
        act(&mut game, Action::SelectLibrary { card: cards[0] });
        settle(&mut game);
        for (index, card) in cards.into_iter().enumerate() {
            let expected = if [0, 4].contains(&index) {
                Zone::Hand
            } else {
                Zone::Graveyard
            };
            assert_eq!(game.object_view(card).zone, expected);
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn draw_step_replacement_works_without_a_spell_and_when_the_library_is_empty() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &DRAW_LOOK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let previous = game.state.players[player.index()].library.clone();
    for card in previous {
        game.move_object(card, Zone::Exile);
    }
    spawn(&mut game, player, giant, Zone::Battlefield);
    let one = put(&mut game, player, "Plains", Zone::Library);
    let two = put(&mut game, player, "Island", Zone::Library);
    let three = put(&mut game, player, "Swamp", Zone::Library);
    game.state.step = Step::Upkeep;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.step, Step::Draw);
    assert!(game.state.resolving.is_none());
    act(&mut game, Action::SelectLibrary { card: one });
    assert_eq!(game.object_view(one).zone, Zone::Hand);
    assert_eq!(game.object_view(two).zone, Zone::Graveyard);
    assert_eq!(game.object_view(three).zone, Zone::Graveyard);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    game.state.step = Step::Upkeep;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.step, Step::Draw);
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.outcome().is_none());
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

const POWER_COLLECTOR: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledCreatureEntersOrDiesIfGreaterPower,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn greater_power_collector_rechecks_the_two_events_against_its_current_power() {
    let collector_def = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(collector_def, &POWER_COLLECTOR)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let collector = spawn(&mut game, player, collector_def, Zone::Battlefield);
        let defender = put(&mut game, player, "Portcullis Vine", Zone::Hand);
        cast(&mut game, defender, None);
        settle(&mut game);
        assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 0);

        let opponent = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        game.move_object(opponent, Zone::Graveyard);
        game.prepare_triggers();
        assert!(game.state.stack.is_empty());

        let entering = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let dying = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        cast(&mut game, entering, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.stack.len(), 1);
        game.move_object(dying, Zone::Graveyard);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 2);
        settle(&mut game);
        assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 1);
    }
}

#[test]
fn greater_power_collector_uses_the_entrants_latest_departure_and_signed_power() {
    let collector_def = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(collector_def, &POWER_COLLECTOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let collector = spawn(&mut game, player, collector_def, Zone::Battlefield);
    game.state.objects[collector as usize].growth.power = -3;
    let entrant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);

    let at_trigger = game.snapshot();
    game.state.objects[entrant as usize].growth.power = -5;
    game.move_object(entrant, Zone::Exile);
    game.move_object(entrant, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 0);

    game.restore(&at_trigger).unwrap();
    game.state.objects[entrant as usize].growth.power = -3;
    game.move_object(entrant, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.counter_count(collector, CounterKind::PlusOne), 1);
}

const CREATURE_OWNERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::OwnersGainControlOfOwnedCreatures],
    ),
    ..CardRules::EMPTY
};

#[test]
fn creature_owners_receive_current_creatures_from_both_sides_with_a_new_timestamp() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &CREATURE_OWNERS)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let returned = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut game, player, "Springleaf Drum", Zone::Battlefield);
    let land = put(&mut game, opponent, "Plains", Zone::Battlefield);
    game.record_fixed_control_batch([
        (game.object_ref(own), opponent),
        (game.object_ref(theirs), player),
        (game.object_ref(returned), opponent),
        (game.object_ref(artifact), opponent),
        (game.object_ref(land), player),
    ]);
    game.record_control(game.object_ref(returned), player, Some(game.state.turn));

    let effect = spawn(&mut game, player, opt, Zone::Hand);
    cast(&mut game, effect, None);
    settle(&mut game);
    assert_eq!(game.object_view(own).controller, player);
    assert_eq!(game.object_view(theirs).controller, opponent);
    assert_eq!(game.object_view(returned).controller, player);
    assert_eq!(game.object_view(artifact).controller, opponent);
    assert_eq!(game.object_view(land).controller, player);
    game.finish_cleanup();
    assert_eq!(game.object_view(returned).controller, player);
    assert_eq!(game.object_view(artifact).controller, opponent);
}

const GRAVEYARD_CREATURES: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
}));

const GREEN_PERMANENT_LOOK: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 0,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Permanent,
                    LibrarySelectionFilter::Color(ChoiceColor::Green),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Amount(GRAVEYARD_CREATURES),
            destination: LibraryPickDestination::Battlefield,
            public: true,
            maximum_mana_value: Some(GRAVEYARD_CREATURES),
        })],
    }],
    ..CardRules::EMPTY
};

#[test]
fn public_library_choice_filters_color_membership_with_live_mana_value_ceiling() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &GREEN_PERMANENT_LOOK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let effect = spawn(&mut game, player, giant, Zone::Hand);
    for _ in 0..4 {
        put(&mut game, player, "Bear Cub", Zone::Graveyard);
    }
    let cards = [
        "Tatyova, Benthic Druid",
        "Colossal Dreadmaw",
        "Cultivate",
        "Shock",
        "Pollenbright Druid",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    cast(&mut game, effect, None);
    assert_eq!(game.state.stack.len(), 2);
    let late_card = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    game.move_object(late_card, Zone::Graveyard);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let choice = game.observe(player).library_selection.unwrap();
    assert_eq!(
        choice.candidates,
        [cards[4], cards[0]].map(|card| game.object_ref(card))
    );
    assert_eq!(
        game.observe(player.other())
            .library_selection
            .unwrap()
            .remaining
            .len(),
        5
    );
    assert!(
        game.legal_actions()
            .contains(&Action::FinishLibrarySelection)
    );
    let start = game.snapshot();
    act(&mut game, Action::SelectLibrary { card: cards[0] });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(effect).zone, Zone::Stack);
    assert_eq!(game.object_view(cards[0]).zone, Zone::Battlefield);
    let remaining = &game.state.players[player.index()].library;
    assert!(cards[1..].iter().all(|card| remaining[..4].contains(card)));

    game.restore(&start).unwrap();
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(effect).zone, Zone::Stack);
    let remaining = &game.state.players[player.index()].library;
    assert!(cards.iter().all(|card| remaining[..5].contains(card)));
}

const OWN_LAND_TO_TOP: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::PutOwnedGraveyardCardOnTop { kinds: 2 },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: Some(0),
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn mill_can_choose_either_old_or_fresh_owned_land_without_targeting() {
    let bear = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &OWN_LAND_TO_TOP)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let cast_source = spawn(&mut game, p, bear, Zone::Hand);
    put(
        &mut game,
        p.other(),
        "Dennick, Pious Apprentice",
        Zone::Battlefield,
    );
    let other_land = put(&mut game, p.other(), "Plains", Zone::Graveyard);
    let old_land = put(&mut game, p, "Island", Zone::Graveyard);
    let fresh_land = put(&mut game, p, "Swamp", Zone::Library);
    let fresh_spell = put(&mut game, p, "Opt", Zone::Library);
    let fresh_creature = put(&mut game, p, "Bear Cub", Zone::Library);

    cast(&mut game, cast_source, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    let action = |game: &Game, card| Action::ChooseEffectObject {
        object: game.object_ref(card),
    };
    let options = game.legal_actions();
    for land in [old_land, fresh_land] {
        assert!(options.contains(&action(&game, land)));
    }
    for bad in [other_land, fresh_spell, fresh_creature] {
        assert!(!options.contains(&action(&game, bad)));
    }
    let saved = game.snapshot();
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.object_view(fresh_land).zone, Zone::Graveyard);

    game.restore(&saved).unwrap();
    let choose = action(&game, fresh_land);
    act(&mut game, choose);
    assert_eq!(game.object_view(fresh_land).zone, Zone::Library);
    assert_eq!(game.top_library_card(p), Some(fresh_land));
    assert!(game.observe(p.other()).known_library_top[p.index()].is_some());
    assert_eq!(game.object_view(old_land).zone, Zone::Graveyard);
}

const QUALIFYING_UPKEEP_EXILE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileGraveyardCardsOfKindsThenSkip {
                kinds: 1,
                amount: 1,
                skip: 1,
            },
            Instruction::SacrificeSource,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn required_upkeep_exile_cannot_pay_with_a_noncreature_or_an_opponents_card() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &QUALIFYING_UPKEEP_EXILE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, giant, Zone::Battlefield);
    let own = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    let other = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    let before = game.snapshot();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(p).effect_choice.is_some());
    let action = |game: &Game, card| Action::Sacrifice {
        object: game.object_ref(card),
    };
    for invalid in [land, other] {
        assert!(!game.legal_actions().contains(&action(&game, invalid)));
    }
    assert!(!game.legal_actions().contains(&Action::DeclineEffectPayment));
    let choose = action(&game, own);
    act(&mut game, choose);
    assert_eq!(game.object_view(own).zone, Zone::Exile);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);

    game.restore(&before).unwrap();
    game.move_object(own, Zone::Hand);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}

const DESTRUCTION_LIFE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::DestroyTargetGainLifeEqualToughness],
    ),
    ..CardRules::EMPTY
};

#[test]
fn destruction_life_uses_resolution_toughness_even_when_destruction_is_prevented() {
    let shock = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(shock, &DESTRUCTION_LIFE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut game, p, shock, Zone::Hand);
    let life = game.state.players[p.index()].life;
    cast(&mut game, spell, Some(Target::Card(victim)));
    let saved = game.snapshot();

    for indestructible in [false, true] {
        game.restore(&saved).unwrap();
        game.add_counter(victim, CounterKind::PlusOne, 2);
        if indestructible {
            game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, life + 5);
        assert_eq!(
            game.object_view(victim).zone,
            if indestructible {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
    game.restore(&saved).unwrap();
    game.move_object(victim, Zone::Exile);
    game.move_object(victim, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, life);
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
}

const PROTECTED_UNTAP_KEYWORDS: Keywords = Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE);
const PROTECTED_UNTAP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::UntapPermanentGroupAndGrantKeywords {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            keywords: PROTECTED_UNTAP_KEYWORDS,
        }],
    ),
    ..CardRules::EMPTY
};

const ARTIFACT_CREATURE_ANIMATOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: 0,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::AnimateArtifactTargetsWhileSourceTapped { base: (4, 4) }],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn untap_and_keyword_grant_keep_the_same_creature_group_through_the_untap() {
    let opt = Card::from_name("Opt").unwrap();
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules =
        fixture_rules::activate(&[(opt, &PROTECTED_UNTAP), (bear, &ARTIFACT_CREATURE_ANIMATOR)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let animator = spawn(&mut game, p, bear, Zone::Battlefield);
    let quiet = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let stunned = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let animated = put(&mut game, p, "Springleaf Drum", Zone::Battlefield);
    let ordinary = put(&mut game, p, "Springleaf Drum", Zone::Battlefield);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: animator,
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
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(animator).tapped);
    assert!(game.object_view(animated).is_creature());
    game.state.objects[stunned as usize].tapped = true;
    game.add_counter(stunned, CounterKind::Stun, 1);
    game.state.objects[animated as usize].tapped = true;

    let spell = spawn(&mut game, p, opt, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert!(!game.object_view(animator).tapped);
    assert!(!game.object_view(animated).tapped);
    assert!(!game.object_view(animated).is_creature());
    assert!(game.object_view(stunned).tapped);
    assert_eq!(game.counter_count(stunned, CounterKind::Stun), 0);
    for card in [animator, quiet, stunned, animated] {
        assert!(
            game.object_view(card)
                .keywords
                .contains(PROTECTED_UNTAP_KEYWORDS)
        );
    }
    for card in [other, ordinary] {
        assert!(
            !game
                .object_view(card)
                .keywords
                .contains(PROTECTED_UNTAP_KEYWORDS)
        );
    }
}

const UNRESTRICTED_ABILITY_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::HEXPROOF,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControllerCannotCastNoncreatureSpells],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::BattlefieldAnyPlayer,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveAbilities {
            subject: Subject::Source,
            duration: AnimationDuration::EndOfTurn,
        }],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn either_seat_can_pay_to_remove_an_exact_sources_abilities_at_instant_speed() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &UNRESTRICTED_ABILITY_SOURCE)]);
    let owner = Player::P0;
    for actor in [owner, owner.other()] {
        let mut game = scenario(owner);
        let source = spawn(&mut game, owner, giant, Zone::Battlefield);
        let own_spell = put(&mut game, owner, "Opt", Zone::Hand);
        let opposing_spell = put(&mut game, owner.other(), "Shock", Zone::Hand);
        let announce = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let can_cast_own = |game: &Game| {
            game.legal_actions().iter().any(|action| {
                matches!(action, Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == own_spell)
            })
        };
        let can_shock_source = |game: &Game| {
            game.legal_actions().iter().any(|action| {
                matches!(action, Action::Cast { card, target: Some(Target::Card(target)), .. } if *card == opposing_spell && *target == source)
            })
        };
        game.state.step = Step::Upkeep;
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::HEXPROOF)
        );
        assert!(!can_cast_own(&game));
        game.state.priority = owner.other();
        assert!(!can_shock_source(&game));

        game.state.priority = actor;
        game.state.players[actor.index()].mana = [0; 6];
        assert!(!game.legal_actions().contains(&announce));
        game.state.players[actor.index()].mana[5] = 2;
        let other_mana = game.state.players[actor.other().index()].mana;
        act(&mut game, announce.clone());
        pay(&mut game);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(packet.controller, actor);
        assert_eq!(packet.source.unwrap().object, game.object_ref(source));
        assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
        assert_eq!(game.state.players[actor.other().index()].mana, other_mana);

        let on_stack = game.snapshot();
        game.move_object(source, Zone::Exile);
        game.move_object(source, Zone::Battlefield);
        settle(&mut game);
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::HEXPROOF)
        );

        game.restore(&on_stack).unwrap();
        settle(&mut game);
        assert!(
            !game
                .object_view(source)
                .keywords
                .contains(Keywords::HEXPROOF)
        );
        game.state.priority = owner;
        game.state.players[owner.index()].mana[1] = 1;
        assert!(can_cast_own(&game));
        assert!(!game.legal_actions().contains(&announce));

        game.state.priority = owner.other();
        game.state.players[owner.other().index()].mana[3] = 2;
        assert!(can_shock_source(&game));
        assert!(!game.legal_actions().contains(&announce));
        game.grant_keyword_effects(&[source], game.object_ref(source), Keywords::TRAMPLE);
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::TRAMPLE)
        );
    }
}

const RETURN_MAXIMUM_FILTER: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    keywords: Keywords::NONE,
    other: false,
    source_only: false,
    nonland: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

const fn return_maximum_then_discard(players: PlayerSet) -> CardRules {
    let program = match players {
        PlayerSet::Each => &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGreatestManaValueNonlandToHand,
                players: PlayerSet::Each,
                filter: RETURN_MAXIMUM_FILTER,
                amount: 1,
                optional_skip: None,
            },
            Instruction::Discard(PlayerSet::Each, 1),
        ],
        _ => &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGreatestManaValueNonlandToHand,
                players: PlayerSet::Opponent,
                filter: RETURN_MAXIMUM_FILTER,
                amount: 1,
                optional_skip: None,
            },
            Instruction::Discard(PlayerSet::Opponent, 1),
        ],
    };
    CardRules {
        effect: Effect::Spell(TargetPlan::NONE, program),
        ..CardRules::EMPTY
    }
}

const RETURN_MAXIMUM_OPPONENT: CardRules = return_maximum_then_discard(PlayerSet::Opponent);
const RETURN_MAXIMUM_EACH: CardRules = return_maximum_then_discard(PlayerSet::Each);

#[test]
fn greatest_mana_value_return_offers_tied_hexproof_permanents_then_discards() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &RETURN_MAXIMUM_OPPONENT)]);
    let p = Player::P0;
    let opponent = p.other();
    let mut game = scenario(p);
    let chosen = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[chosen as usize].gained_keywords = Keywords::HEXPROOF;
    let tied = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.record_control(game.object_ref(tied), opponent, None);
    let low = put(&mut game, opponent, "Springleaf Drum", Zone::Battlefield);
    let own_large = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let discardable = put(&mut game, opponent, "Mountain", Zone::Hand);
    let effect = spawn(&mut game, p, opt, Zone::Hand);
    cast(&mut game, effect, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    assert_eq!(game.actor(), Some(opponent));
    let expected = [chosen, tied].map(|card| game.object_ref(card));
    for viewer in [p, opponent] {
        let choice = game.observe(viewer).effect_choice.unwrap();
        assert_eq!(choice.candidates, expected);
        assert!(!choice.optional);
    }
    let select = |game: &Game, card| Action::ChooseEffectObject {
        object: game.object_ref(card),
    };
    for invalid in [low, own_large] {
        assert!(!game.legal_actions().contains(&select(&game, invalid)));
    }
    let saved = game.snapshot();
    let choose = select(&game, chosen);
    act(&mut game, choose);
    assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    assert_eq!(game.object_view(tied).zone, Zone::Battlefield);
    act(&mut game, Action::Discard { card: chosen });
    assert_eq!(game.object_view(chosen).zone, Zone::Graveyard);

    game.restore(&saved).unwrap();
    let choose = select(&game, tied);
    act(&mut game, choose);
    assert_eq!(game.object_view(tied).zone, Zone::Hand);
    assert_eq!(game.object_view(tied).owner, p);
    assert!(
        !game
            .legal_actions()
            .contains(&Action::Discard { card: tied })
    );
    act(&mut game, Action::Discard { card: discardable });
    assert_eq!(game.object_view(tied).zone, Zone::Hand);
}

#[test]
fn greater_mana_value_land_excludes_lower_nonlands_and_discard_still_happens() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &RETURN_MAXIMUM_OPPONENT)]);
    let p = Player::P0;
    let opponent = p.other();
    let mut game = scenario(p);
    let low = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let greater = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let moon = put(&mut game, p, "Imprisoned in the Moon", Zone::Hand);
    cast(&mut game, moon, Some(Target::Card(greater)));
    settle(&mut game);
    assert!(game.current_kinds(greater) & 2 != 0);
    assert!(game.object_mana_value(greater) > game.object_mana_value(low));

    for with_permanents in [true, false] {
        let saved = game.snapshot();
        if !with_permanents {
            game.move_object(low, Zone::Exile);
            game.move_object(greater, Zone::Exile);
        }
        let discardable = put(&mut game, opponent, "Mountain", Zone::Hand);
        let effect = spawn(&mut game, p, opt, Zone::Hand);
        cast(&mut game, effect, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(opponent));
        assert!(game.observe(opponent).effect_choice.is_none());
        act(&mut game, Action::Discard { card: discardable });
        assert_eq!(game.object_view(discardable).zone, Zone::Graveyard);
        if with_permanents {
            assert_eq!(game.object_view(low).zone, Zone::Battlefield);
            assert_eq!(game.object_view(greater).zone, Zone::Battlefield);
        }
        game.restore(&saved).unwrap();
    }
}

#[test]
fn each_affected_player_chooses_in_apnap_order_before_the_batch_returns() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &RETURN_MAXIMUM_EACH)]);
    let active = Player::P1;
    let caster = active.other();
    let mut game = scenario(active);
    let first = put(&mut game, active, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
    let effect = spawn(&mut game, caster, opt, Zone::Hand);
    game.state.priority = caster;
    cast(&mut game, effect, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for (actor, card) in [(active, first), (caster, second)] {
        assert_eq!(game.actor(), Some(actor));
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for (actor, card) in [(active, first), (caster, second)] {
        assert_eq!(game.actor(), Some(actor));
        act(&mut game, Action::Discard { card });
    }
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn an_opponent_can_pay_for_an_any_player_ability_granted_by_soul_cauldron() {
    const DONOR: CardRules = CardRules {
        activated: &[
            UNRESTRICTED_ABILITY_SOURCE.activated[0],
            ActivatedAbility {
                origin: ActivationOrigin::Battlefield,
                ..UNRESTRICTED_ABILITY_SOURCE.activated[0]
            },
        ],
        ..UNRESTRICTED_ABILITY_SOURCE
    };
    const RECIPIENT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        keywords: Keywords::HEXPROOF,
        ..CardRules::EMPTY
    };
    let giant = Card::from_name("Hill Giant").unwrap();
    let bears = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &DONOR), (bears, &RECIPIENT)]);
    let controller = Player::P0;
    let actor = controller.other();
    let mut game = scenario(controller);
    let cauldron = put(
        &mut game,
        controller,
        "Agatha's Soul Cauldron",
        Zone::Battlefield,
    );
    let donor = spawn(&mut game, controller, giant, Zone::Graveyard);
    let borrower = spawn(&mut game, controller, bears, Zone::Battlefield);
    let unmarked = spawn(&mut game, controller, bears, Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: cauldron,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(donor),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(borrower),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Exile);
    assert_eq!(game.counter_count(borrower, CounterKind::PlusOne), 1);

    let exiled = game.object_ref(donor);
    let announce = |card, ability| Action::AnnounceBorrowedAbility {
        card,
        exiled,
        ability,
        counter_payment: Counters::default(),
    };
    assert!(game.legal_actions().contains(&announce(borrower, 1)));
    game.state.step = Step::Upkeep;
    game.state.priority = actor;
    game.state.players[actor.index()].mana = [0; 6];
    let first_land = put(&mut game, actor, "Forest", Zone::Battlefield);
    assert!(!game.legal_actions().contains(&announce(borrower, 0)));
    let second_land = put(&mut game, actor, "Forest", Zone::Battlefield);
    assert!(game.legal_actions().contains(&announce(borrower, 0)));
    assert!(!game.legal_actions().contains(&announce(borrower, 1)));
    assert!(!game.legal_actions().contains(&announce(unmarked, 0)));

    let controller_mana = game.state.players[controller.index()].mana;
    let source = game.object_ref(borrower);
    let action = announce(borrower, 0);
    let index = game
        .legal_actions()
        .iter()
        .position(|choice| *choice == action)
        .unwrap();
    let saved = game.snapshot();
    act(&mut game, action);
    let announced = game.snapshot();
    game.restore(&saved).unwrap();
    game.apply_index(actor, game.revision(), index).unwrap();
    assert_eq!(game.snapshot(), announced);
    for card in [first_land, second_land] {
        act(&mut game, Action::TapMana { card });
    }
    pay(&mut game);
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.controller, actor);
    assert_eq!(packet.source_identity(), Some((source, giant)));
    assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
    assert_eq!(game.state.players[controller.index()].mana, controller_mana);
    settle(&mut game);
    assert!(
        !game
            .object_view(borrower)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
    assert!(
        game.object_view(unmarked)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
    assert_eq!(game.counter_count(borrower, CounterKind::PlusOne), 1);
    assert!(game.observe(actor).borrowed_abilities.is_empty());
}

#[test]
fn a_mutation_component_keeps_its_any_player_activation_below_the_top_card() {
    const MUTATING_DONOR: CardRules = CardRules {
        extras: &rustmage_core::cards::authored::CardExtras {
            mutate: Some(&MutateSpec {
                costs: &[ManaCost {
                    generic: 1,
                    colored: [0; 6],
                }],
                from_graveyard: false,
            }),
            ..rustmage_core::cards::authored::CardExtras::EMPTY
        },
        ..UNRESTRICTED_ABILITY_SOURCE
    };
    let giant = Card::from_name("Hill Giant").unwrap();
    let parcelbeast = Card::from_name("Parcelbeast").unwrap();
    let _rules = fixture_rules::activate(&[(giant, &MUTATING_DONOR)]);
    let controller = Player::P0;
    let actor = controller.other();
    for (anchor, donor, on_top) in [(giant, parcelbeast, true), (parcelbeast, giant, false)] {
        let mut game = scenario(controller);
        let source = spawn(&mut game, controller, anchor, Zone::Battlefield);
        let mutating = spawn(&mut game, controller, donor, Zone::Hand);
        let mutation = game
            .legal_actions()
            .into_iter()
            .find(
                |action| matches!(action, Action::AnnounceMutate { card, .. } if *card == mutating),
            )
            .unwrap();
        act(&mut game, mutation);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(source),
            },
        );
        pay(&mut game);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::ChooseMutationPlacement { on_top });
        settle(&mut game);
        assert_eq!(game.object_view(source).name, "Parcelbeast");
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::HEXPROOF)
        );

        game.state.priority = actor;
        let exact = game.object_ref(source);
        let actions = game.legal_actions();
        let activation = actions
            .iter()
            .find(|action| match action {
                Action::AnnounceActivate {
                    card, ability: 0, ..
                } => anchor == giant && *card == source,
                Action::AnnounceInheritedAbility { source, .. } => {
                    donor == giant && *source == exact
                }
                _ => false,
            })
            .unwrap_or_else(|| panic!("missing activation for {anchor:?}, {donor:?}: {actions:?}"));
        act(&mut game, activation.clone());
        pay(&mut game);
        assert_eq!(game.state.stack.last().unwrap().controller, actor);
        assert_eq!(
            game.state.stack.last().unwrap().source_identity(),
            Some((exact, giant))
        );
        settle(&mut game);
        assert!(
            !game
                .object_view(source)
                .keywords
                .contains(Keywords::HEXPROOF)
        );
    }
}
