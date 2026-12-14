//! Zone entry causes, layer-four land characteristics, and paid modal lands.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const LAND_STATS: StatExpr = StatExpr {
    value: StatValue::CONTROLLER_LANDS,
    multiplier: 1,
    offset: 0,
};
const LAND_CREATURE_STATS: DynamicStats = DynamicStats {
    power: Some(LAND_STATS),
    toughness: Some(LAND_STATS),
};
const LAND_CREATURES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Cda,
            fragments: &[StaticAbilityFragment::DynamicStats(0, LAND_CREATURE_STATS)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(
                    BasicLandType::Forest,
                ),
            ],
        },
    ],
    extras: &CardExtras {
        dynamic_stats: Some(LAND_CREATURE_STATS),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const NONBASIC_TAP: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NonbasicLandsEnterTapped],
    }],
    ..CardRules::EMPTY
};
const NONBASIC_MOUNTAINS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::NonbasicLandTypeWhileCounter {
            kind: BasicLandType::Mountain,
            counter: CounterKind::PlusOne,
        }],
    }],
    ..CardRules::EMPTY
};
const LAND_MULTIPLIER: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::AdditionalTriggers {
                scope: AdditionalTriggerScope::ControlledLandEntry,
                condition: StatValue::Fixed(1),
            },
            StaticAbilityFragment::PlayLandFromGraveyard,
        ],
    }],
    ..CardRules::EMPTY
};
const LANDFALL: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::LandEntersYou,
    targets: TargetPlan::NONE,
    program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
};
const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[LANDFALL],
    ..CardRules::EMPTY
};
const MULTIPLE_EVENTS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        LANDFALL,
        TriggeredAbility {
            condition: TriggerCondition::CreatureEntersYou,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
            ..LANDFALL
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCastOrLandPlayedBy(CastRelation::You),
            program: &[Instruction::GainLife(PlayerSet::Controller, 5)],
            ..LANDFALL
        },
    ],
    ..WATCHER
};
const OPPONENT_LAND_RETURN: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentLandEntersAfterAnother,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnToHand,
            players: PlayerSet::EventPlayer,
            filter: SacrificeFilter {
                kinds: 2,
                keywords: Keywords::NONE,
                other: false,
                source_only: false,
                nonland: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
const PAID_LAND: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::PayLife(3),
    ..CardRules::EMPTY
};
const ETB_LAND: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 10)],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn enter(game: &mut Game, objects: &[(CardId, Player)]) {
    let moves = objects
        .iter()
        .map(|&(card, controller)| {
            let mut movement = game.entry_move(card, Zone::Battlefield, false);
            movement.controller = controller;
            movement
        })
        .collect();
    game.stage_entries(moves, None);
    game.advance_entries();
    game.prepare_triggers();
    order_triggers(game);
}

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

fn choose_return(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseEffectObject {
            object: game.object_ref(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(game, Action::FinishEffectChoice);
    }
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn additive_forest_types_and_land_cda_track_control_and_leave_other_zones_alone() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LAND_CREATURES)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
        let other_copy = spawn(&mut game, p, Card::HillGiant, Zone::Graveyard);
        let own_bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        let opposing_bear = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
        let held_bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
        let token = spawn(&mut game, p, Card::DrakeToken, Zone::Battlefield);
        let island = spawn(&mut game, p, named("Island"), Zone::Battlefield);
        for id in [source, own_bear] {
            let view = game.object_view(id);
            assert_eq!(view.kinds & 3, 3);
            assert!(view.has_subtype("Forest"));
            assert!(!view.card.is_basic_land());
        }
        assert!(game.object_view(own_bear).has_subtype("Bear"));
        assert!(game.object_view(island).has_subtype("Island"));
        assert!(!game.object_view(island).has_subtype("Forest"));
        for id in [other_copy, opposing_bear, held_bear, token] {
            let view = game.object_view(id);
            assert_eq!(view.kinds & 3, 1);
            assert!(!view.has_subtype("Forest"));
        }
        for id in [source, other_copy] {
            let view = game.object_view(id);
            assert_eq!((view.power, view.toughness), (3, 3));
        }
        reject(&mut game, Action::PlayLand { card: held_bear });
        let green = [0, 0, 0, 0, 1, 0];
        game.state.players[p.index()].mana = [0; 6];
        act(&mut game, Action::TapMana { card: own_bear });
        assert_eq!(game.state.players[p.index()].mana, green);

        game.record_control(game.object_ref(own_bear), p.other(), None);
        assert_eq!(game.object_view(own_bear).kinds & 3, 1);
        assert_eq!(game.object_view(source).power, 2);
        game.move_object(source, Zone::Exile);
        assert_eq!(game.object_view(other_copy).power, 1);
        assert_eq!(game.object_view(source).power, 1);
        assert_eq!(
            game.observe(p).players[p.index()].lands_entered_this_turn,
            0
        );
    }
}

#[test]
fn prospective_land_entry_sees_its_own_provider_but_not_simultaneous_peers() {
    let tapper = named("Swiftfoot Boots");
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &LAND_CREATURES),
        (Card::GrizzlyBears, &WATCHER),
        (tapper, &NONBASIC_TAP),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    spawn(&mut game, p, tapper, Zone::Battlefield);
    let watcher = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let provider = spawn(&mut game, p, Card::HillGiant, Zone::Exile);
    let peer = put(&mut game, p, "Bear Cub", Zone::Exile);
    let moves = [provider, peer]
        .map(|card| game.entry_move(card, Zone::Battlefield, false))
        .to_vec();
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let forecast = FundingState::from_game(&game, &goal);
    let mut projected = None;
    forecast.visit_entry_moves(moves, true, None, &mut |world| {
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        projected = Some([provider, peer].map(|id| {
            let entry = query.object_view(id);
            (entry.kinds, entry.tapped, entry.has_subtype("Forest"))
        }));
        true
    });
    enter(&mut game, &[(provider, p), (peer, p)]);
    assert_eq!(projected, Some([(3, true, true), (3, false, true)]));
    assert_eq!(
        [provider, peer].map(|id| {
            let entry = game.object_view(id);
            (entry.kinds, entry.tapped, entry.has_subtype("Forest"))
        }),
        projected.unwrap()
    );
    assert!(game.object_view(watcher).has_subtype("Forest"));
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].life, STARTING_LIFE + 2);
    assert_eq!(
        game.observe(p).players[p.index()].lands_entered_this_turn,
        2
    );
}

#[test]
fn a_dependent_basic_land_setter_follows_the_effect_giving_land_and_forest() {
    let setter = named("Swiftfoot Boots");
    let _rules = fixture_rules::activate(&[
        (setter, &NONBASIC_MOUNTAINS),
        (Card::HillGiant, &LAND_CREATURES),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let mountain_source = spawn(&mut game, p.other(), setter, Zone::Battlefield);
    game.add_counter(mountain_source, CounterKind::PlusOne, 1);
    let creature = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let provider = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let basics = spawn(&mut game, p, named("Island"), Zone::Battlefield);
    let effective = game.object_view(creature);
    assert_eq!(effective.kinds & 3, 3);
    assert!(effective.has_subtype("Bear"));
    assert!(effective.has_subtype("Mountain"));
    assert!(!effective.has_subtype("Forest"));
    assert!(game.object_view(basics).has_subtype("Island"));
    game.move_object(mountain_source, Zone::Graveyard);
    assert!(game.object_view(creature).has_subtype("Forest"));
    assert!(!game.object_view(creature).has_subtype("Mountain"));
    assert_eq!(game.object_view(provider).power, 3);
}

#[test]
fn land_cause_multipliers_are_additive_and_see_generic_entry_and_self_entry() {
    let multiplier = named("Serra Angel");
    let island = named("Island");
    let _rules = fixture_rules::activate(&[
        (multiplier, &LAND_MULTIPLIER),
        (Card::HillGiant, &LAND_CREATURES),
        (Card::GrizzlyBears, &MULTIPLE_EVENTS),
        (island, &ETB_LAND),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    spawn(&mut game, p, multiplier, Zone::Battlefield);
    let simultaneous = spawn(&mut game, p, multiplier, Zone::Graveyard);
    let peer = put(&mut game, p, "Bear Cub", Zone::Exile);
    enter(&mut game, &[(simultaneous, p), (peer, p)]);
    assert_eq!(game.state.stack.len(), 12);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].life, STARTING_LIFE + 18);

    let land = spawn(&mut game, p, island, Zone::Graveyard);
    let second = spawn(&mut game, p, Card::Forest, Zone::Graveyard);
    act(&mut game, Action::PlayLand { card: land });
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 7);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].life, STARTING_LIFE + 56);
    reject(&mut game, Action::PlayLand { card: second });
}

#[test]
fn simultaneous_first_lands_bind_the_recipient_and_each_untargeted_return() {
    let enchantment = named("Omniscience");
    let multiplier = named("Serra Angel");
    let _rules = fixture_rules::activate(&[
        (enchantment, &OPPONENT_LAND_RETURN),
        (multiplier, &LAND_MULTIPLIER),
    ]);
    for p in [Player::P0, Player::P1] {
        let other = p.other();
        let mut game = scenario(p);
        let source = spawn(&mut game, p, enchantment, Zone::Battlefield);
        spawn(&mut game, p, multiplier, Zone::Battlefield);
        let controlled = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
        let borrowed = spawn(&mut game, p, named("Island"), Zone::Battlefield);
        game.record_control(game.object_ref(borrowed), other, None);
        let first = spawn(&mut game, p, Card::Forest, Zone::Hand);
        let second = spawn(&mut game, other, named("Island"), Zone::Graveyard);
        let nonland = spawn(&mut game, other, Card::GrizzlyBears, Zone::Battlefield);

        enter(&mut game, &[(first, other), (second, other)]);
        assert_eq!(game.state.stack.len(), 4);
        assert!(
            game.state
                .stack
                .iter()
                .all(|packet| { packet.event_player == Some(other) && packet.targets.is_empty() })
        );
        assert_eq!(
            game.observe(p).players[p.index()].lands_entered_this_turn,
            0
        );
        assert_eq!(
            game.observe(other).players[other.index()].lands_entered_this_turn,
            2
        );
        game.record_control(game.object_ref(source), other, None);

        resolve_top(&mut game);
        assert_eq!(game.actor(), Some(other));
        let choice = game.observe(other).effect_choice.unwrap();
        assert_eq!(choice.kind, EffectChoiceKind::ReturnToHand);
        assert_eq!(choice.required[other.index()], 1);
        assert!(choice.candidates.contains(&game.object_ref(borrowed)));
        assert!(!choice.candidates.contains(&game.object_ref(controlled)));
        assert!(!choice.candidates.contains(&game.object_ref(nonland)));
        let action = Action::ChooseEffectObject {
            object: game.object_ref(borrowed),
        };
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        assert_eq!(
            indexed.apply_index(p, indexed.revision(), index),
            Err(Error::WrongActor)
        );
        indexed
            .apply_index(other, indexed.revision(), index)
            .unwrap();
        act(&mut game, action.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        if game.legal_actions().contains(&Action::FinishEffectChoice) {
            act(&mut game, Action::FinishEffectChoice);
        }
        let returned = game.object_view(borrowed);
        assert_eq!((returned.zone, returned.owner), (Zone::Hand, p));

        for next in [first, second] {
            resolve_top(&mut game);
            assert_eq!(game.actor(), Some(other));
            choose_return(&mut game, next);
        }
        settle(&mut game);
        assert!(game.on_battlefield(controlled) && game.on_battlefield(nonland));
        assert_eq!(
            game.observe(other).players[other.index()].lands_entered_this_turn,
            2
        );
    }
}

#[test]
fn previous_land_entries_count_after_leaving_or_changing_control() {
    let enchantment = named("Omniscience");
    let _rules = fixture_rules::activate(&[(enchantment, &OPPONENT_LAND_RETURN)]);
    let p = Player::P0;
    let other = p.other();
    let mut game = scenario(p);
    let first = spawn(&mut game, other, Card::Forest, Zone::Hand);
    let changed = spawn(&mut game, other, named("Island"), Zone::Exile);
    let own = spawn(&mut game, p, named("Island"), Zone::Hand);
    enter(&mut game, &[(first, other)]);
    spawn(&mut game, p, enchantment, Zone::Battlefield);
    enter(&mut game, &[(own, p)]);
    assert!(game.state.stack.is_empty());
    game.move_object(first, Zone::Graveyard);
    enter(&mut game, &[(changed, other)]);
    assert_eq!(game.state.stack.len(), 1);
    game.record_control(game.object_ref(changed), p, None);
    settle(&mut game);
    assert!(game.on_battlefield(changed));
    assert_eq!(
        game.observe(other).players[other.index()].lands_entered_this_turn,
        2
    );
}

#[test]
fn a_pending_back_face_life_payment_reveals_only_the_played_land_to_both_viewers() {
    let back = named("Island");
    let rules = fixture_rules::activate(&[(back, &PAID_LAND), (Card::GrizzlyBears, &WATCHER)]);
    let front = named("Negate");
    rules.pair_faces(front, back);
    for p in [Player::P0, Player::P1] {
        for starting_life in [2, STARTING_LIFE] {
            let mut game = scenario(p);
            game.state.players[p.index()].life = starting_life;
            spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
            let modal = spawn(&mut game, p, front, Zone::Hand);
            let hidden = spawn(&mut game, p, Card::Forest, Zone::Hand);
            let reference = game.object_ref(modal);
            let play = Action::PlayLandBack { card: modal };
            let mut indexed = game.clone();
            let index = indexed
                .legal_actions()
                .iter()
                .position(|candidate| candidate == &play)
                .unwrap();
            indexed.apply_index(p, indexed.revision(), index).unwrap();
            act(&mut game, play);
            assert_eq!(game.snapshot(), indexed.snapshot());
            assert!(
                game.observe(p.other())
                    .objects
                    .iter()
                    .all(|object| object.id != hidden)
            );
            let pay_life = Action::ChooseEntryLife { pay: true };
            if starting_life < 3 {
                assert!(game.observe(p).entry_life.is_none());
                assert!(game.observe(p.other()).entry_life.is_none());
                reject(&mut game, pay_life);
            } else {
                for viewer in [p, p.other()] {
                    let entry = game.observe(viewer).entry_life.unwrap();
                    assert_eq!((entry.object, entry.card, entry.cost), (reference, back, 3));
                    assert!(!entry.already_tapped);
                }
                assert_eq!(game.actor(), Some(p));
                let before_payment = game.snapshot();
                let mut paid = game.clone();
                let mut paid_by_index = game.clone();
                let index = paid
                    .legal_actions()
                    .iter()
                    .position(|candidate| candidate == &pay_life)
                    .unwrap();
                assert_eq!(
                    paid_by_index.apply_index(p.other(), paid_by_index.revision(), index),
                    Err(Error::WrongActor)
                );
                paid_by_index
                    .apply_index(p, paid_by_index.revision(), index)
                    .unwrap();
                act(&mut paid, pay_life);
                assert_eq!(paid.snapshot(), paid_by_index.snapshot());
                paid_by_index.restore(&before_payment).unwrap();
                assert_eq!(paid_by_index.snapshot(), before_payment);
                settle(&mut paid);
                assert!(!paid.object_view(modal).tapped);
                assert_eq!(paid.observe(p).players[p.index()].life, starting_life - 2);
                assert_eq!(
                    paid.observe(p).players[p.index()].lands_entered_this_turn,
                    1
                );
                reject(&mut paid, Action::PlayLand { card: hidden });
                act(&mut game, Action::ChooseEntryLife { pay: false });
            }
            settle(&mut game);
            assert_eq!(game.object_view(modal).card, back);
            assert!(game.object_view(modal).tapped && game.on_battlefield(modal));
            assert_eq!(game.observe(p).players[p.index()].life, starting_life + 1);
            assert_eq!(
                game.observe(p).players[p.index()].lands_entered_this_turn,
                1
            );
            reject(&mut game, Action::PlayLand { card: hidden });
        }
    }
}
