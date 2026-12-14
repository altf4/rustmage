//! Resolution-time attacker selection and pre-event combat and death observers.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CONTROLLED_CREATURES: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
const ATTACK_COUNTERS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounterOnAttackersWithCounter(
            CounterKind::PlusOne,
        )],
    }],
    ..CardRules::EMPTY
};
const COUNTER_BATCH_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CounterBatchPlacedByYou {
            kind: CounterKind::PlusOne,
            filter: CONTROLLED_CREATURES,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const COMBAT_WALKER_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureCombatDamagesPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],
    ..CardRules::EMPTY
};
const CLERIC_DEATH_GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalDeathTrigger {
            condition: StatValue::Count(CountFilter {
                kind: 0,
                subtype: Some("Cleric"),
                ..CONTROLLED_CREATURES
            }),
            ability: 0,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: false,
            nontoken: false,
            subtype: None,
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::Opponent, 1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

fn triggered_by(game: &Game, source: CardId) -> Vec<&SpellView> {
    game.state
        .stack
        .iter()
        .chain(&game.state.ordering_triggers)
        .chain(&game.state.pending_triggers)
        .filter(|item| {
            matches!(item.kind, StackKind::TriggeredAbility { .. })
                && item.source.is_some_and(|origin| origin.id == source)
        })
        .collect()
}

#[test]
fn attacker_counter_batch_uses_current_combat_membership_and_counters() {
    let watcher_definition = named("Impact Tremors");
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &ATTACK_COUNTERS),
        (watcher_definition, &COUNTER_BATCH_OBSERVER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let untapped = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let loses_counter = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let gains_counter = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let removed = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let charge_only = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let nonattacker = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let late = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    for creature in [source, untapped, loses_counter, removed, nonattacker] {
        game.add_counter(creature, CounterKind::PlusOne, 1);
    }
    game.add_counter(charge_only, CounterKind::Charge, 1);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [
        source,
        untapped,
        loses_counter,
        gains_counter,
        removed,
        charge_only,
    ] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    assert_eq!(triggered_by(&game, source).len(), 1);

    let veil = put(&mut game, player, "Snakeskin Veil", Zone::Hand);
    cast(&mut game, veil, Some(Target::Card(gains_counter)));
    resolve_top(&mut game);
    game.state.objects[untapped as usize].tapped = false;
    game.pay_counters(loses_counter, &Counters::of(CounterKind::PlusOne, 1));
    let removed_ref = game.object_ref(removed);
    game.remove_from_combat(removed, removed_ref);
    let mut movement = game.entry_move(late, Zone::Battlefield, true);
    movement.attacking = Some(CombatDefender::Player(opponent));
    movement.effect_counter = Some((CounterKind::PlusOne, 1));
    game.stage_entries(vec![movement], None);
    game.advance_entries();
    assert!(game.object_view(late).attacking);
    assert!(game.object_view(untapped).attacking);
    assert!(!game.object_view(removed).attacking);
    let watcher = spawn(&mut game, player, watcher_definition, Zone::Battlefield);
    let mut indexed = game.clone();
    let before = indexed.snapshot();
    let revision = indexed.revision();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    act(&mut game, Action::Pass);

    assert_eq!(triggered_by(&game, watcher).len(), 1);
    settle(&mut game);
    for creature in [source, untapped, gains_counter, late] {
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
    }
    for creature in [loses_counter, charge_only] {
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 0);
    }
    assert_eq!(game.counter_count(charge_only, CounterKind::Charge), 1);
    for creature in [removed, nonattacker] {
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
    }
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 1);
}

fn reach_walker_hit(game: &mut Game, observer: CardId) {
    for _ in 0..20 {
        if !triggered_by(game, observer).is_empty() {
            return;
        }
        if matches!(game.state.pending, Pending::Damage) {
            let range = game.damage_assignment_range().unwrap();
            act(
                game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            choose(game, |action| {
                matches!(action, Action::Pass | Action::FinishBlockers)
            });
        }
    }
    panic!("combat did not reach the planeswalker observer");
}

#[test]
fn planeswalker_hit_queues_one_untargeted_trigger_per_dealer_even_if_loyalty_runs_out() {
    let observer_definition = named("Impact Tremors");
    let _rules = fixture_rules::activate(&[(observer_definition, &COMBAT_WALKER_OBSERVER)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut root = scenario(player);
    let observer = spawn(&mut root, player, observer_definition, Zone::Battlefield);
    let enemy_observer = spawn(&mut root, opponent, observer_definition, Zone::Battlefield);
    let first = spawn(&mut root, player, Card::GrizzlyBears, Zone::Battlefield);
    let second = spawn(&mut root, player, Card::GrizzlyBears, Zone::Battlefield);
    let player_attacker = spawn(&mut root, player, Card::GrizzlyBears, Zone::Battlefield);
    let walker = put(
        &mut root,
        opponent,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    let walker_ref = root.object_ref(walker);

    let mut noncombat = root.clone();
    noncombat.add_counter(walker, CounterKind::Loyalty, 6);
    let shock = spawn(&mut noncombat, player, Card::Shock, Zone::Hand);
    cast(&mut noncombat, shock, Some(Target::Card(walker)));
    settle(&mut noncombat);
    assert!(triggered_by(&noncombat, observer).is_empty());
    assert_eq!(noncombat.counter_count(walker, CounterKind::Loyalty), 4);

    for loyalty in [4, 6] {
        let mut game = root.clone();
        game.add_counter(walker, CounterKind::Loyalty, loyalty);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        for card in [first, second] {
            act(
                &mut game,
                Action::AttackPlaneswalker {
                    card,
                    defender: walker_ref,
                },
            );
        }
        act(
            &mut game,
            Action::Attack {
                card: player_attacker,
            },
        );
        act(&mut game, Action::FinishAttackers);
        reach_walker_hit(&mut game, observer);
        let hits = triggered_by(&game, observer);
        assert_eq!(hits.len(), 2);
        for dealer in [first, second] {
            assert!(hits.iter().any(|trigger| {
                trigger.targets.is_empty()
                    && trigger.creature_combat_event.as_ref().unwrap().dealer
                        == game.object_ref(dealer)
                    && trigger.damage_received.as_ref().unwrap().recipient == walker_ref
                    && trigger.damage_received.as_ref().unwrap().amount == 2
            }));
        }
        assert!(triggered_by(&game, enemy_observer).is_empty());
        assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 2);
        if loyalty == 4 {
            assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
        } else {
            assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
            let mut blinked = game.clone();
            blinked.move_object(walker, Zone::Exile);
            blinked.move_object(walker, Zone::Battlefield);
            assert_ne!(blinked.object_ref(walker), walker_ref);
            order_triggers(&mut blinked);
            settle(&mut blinked);
            assert_eq!(blinked.object_view(walker).zone, Zone::Battlefield);
        }
        order_triggers(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    }
}

#[test]
fn deathtouch_damage_to_a_planeswalker_uses_the_sacrificed_dealers_traits() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::ControlledDeathtouchCreatureDamagesPlaneswalker,
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyEventPermanent],
        }],
        ..CardRules::EMPTY
    };
    const DEALER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 64,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::Damage(1)],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        }],
        ..CardRules::EMPTY
    };
    const DEATHTOUCH_DEALER: CardRules = CardRules {
        keywords: Keywords::DEATHTOUCH,
        ..DEALER
    };
    let observer_definition = named("Impact Tremors");
    let plain_definition = named("Bear Cub");
    let _rules = fixture_rules::activate(&[
        (observer_definition, &OBSERVER),
        (Card::GrizzlyBears, &DEATHTOUCH_DEALER),
        (plain_definition, &DEALER),
    ]);
    let player = Player::P0;
    let enemy = player.other();
    for (deathtouch, shielded) in [(false, false), (true, true), (true, false)] {
        let mut game = scenario(player);
        let observer = spawn(&mut game, player, observer_definition, Zone::Battlefield);
        let enemy_observer = spawn(&mut game, enemy, observer_definition, Zone::Battlefield);
        let dealer = spawn(
            &mut game,
            player,
            if deathtouch {
                Card::GrizzlyBears
            } else {
                plain_definition
            },
            Zone::Battlefield,
        );
        let walker = put(
            &mut game,
            enemy,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        let recipient = game.object_ref(walker);
        game.add_counter(walker, CounterKind::Loyalty, 4);
        if shielded {
            game.add_counter(walker, CounterKind::Shield, 1);
        }
        let target = Target::Card(walker);
        if let Some(action) = game.legal_actions().into_iter().find(|action| {
            matches!(action, Action::Activate { card, target: Some(subject), .. }
                if *card == dealer && *subject == target)
        }) {
            act(&mut game, action);
        } else {
            act(
                &mut game,
                Action::AnnounceActivate {
                    card: dealer,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            act(&mut game, Action::ChooseTarget { target });
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
            if matches!(game.state.pending, Pending::PayCosts { .. }) {
                pay(&mut game);
            }
        }
        assert_eq!(game.object_view(dealer).zone, Zone::Graveyard);
        resolve_top(&mut game);
        assert!(triggered_by(&game, enemy_observer).is_empty());
        assert_eq!(
            game.counter_count(walker, CounterKind::Loyalty),
            if shielded { 4 } else { 3 }
        );
        if !deathtouch || shielded {
            assert!(triggered_by(&game, observer).is_empty());
            continue;
        }
        let triggers = triggered_by(&game, observer);
        assert_eq!(triggers.len(), 1);
        assert!(triggers[0].targets.is_empty());
        assert_eq!(
            triggers[0].damage_received.as_ref().unwrap().recipient,
            recipient
        );
        let mut blinked = game.clone();
        blinked.move_object(walker, Zone::Exile);
        blinked.move_object(walker, Zone::Battlefield);
        blinked.add_counter(walker, CounterKind::Loyalty, 4);
        assert_ne!(blinked.object_ref(walker), recipient);
        settle(&mut blinked);
        assert_eq!(blinked.object_view(walker).zone, Zone::Battlefield);
        settle(&mut game);
        assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    }
}

#[test]
fn conditional_creature_death_grant_uses_the_world_before_the_entire_batch() {
    let definition = named("Soul-Guide Lantern");
    let _rules = fixture_rules::activate(&[(definition, &CLERIC_DEATH_GRANT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut root = scenario(player);
    let observer = spawn(&mut root, player, definition, Zone::Battlefield);
    let source = root.object_ref(observer);
    let cleric = put(&mut root, player, "Inspiring Overseer", Zone::Battlefield);
    let ally = spawn(&mut root, player, Card::GrizzlyBears, Zone::Battlefield);
    let opposing_cleric = put(&mut root, opponent, "Inspiring Overseer", Zone::Battlefield);
    assert!(root.object_view(cleric).has_subtype("Cleric"));
    let sweep = put(&mut root, player, "Day of Judgment", Zone::Hand);

    let mut no_grant = root.clone();
    no_grant.move_object(cleric, Zone::Exile);
    cast(&mut no_grant, sweep, None);
    settle(&mut no_grant);
    assert_eq!(no_grant.state.players[player.index()].life, STARTING_LIFE);
    assert_eq!(no_grant.state.players[opponent.index()].life, STARTING_LIFE);

    let mut removed_abilities = root.clone();
    removed_abilities.remove_abilities_exact(
        &[source],
        source,
        player,
        AnimationDuration::EndOfTurn,
    );
    cast(&mut removed_abilities, sweep, None);
    settle(&mut removed_abilities);
    assert_eq!(
        removed_abilities.state.players[player.index()].life,
        STARTING_LIFE
    );

    let mut same_departure = root.clone();
    let destroyed =
        [observer, cleric, ally, opposing_cleric].map(|id| same_departure.object_ref(id));
    same_departure.destroy_objects_outcome(destroyed);
    same_departure.prepare_triggers();
    assert_eq!(triggered_by(&same_departure, observer).len(), 2);
    order_triggers(&mut same_departure);
    settle(&mut same_departure);
    assert_eq!(
        same_departure.state.players[player.index()].life,
        STARTING_LIFE + 2
    );

    cast(&mut root, sweep, None);
    resolve_top(&mut root);
    let deaths = triggered_by(&root, observer);
    assert_eq!(deaths.len(), 2);
    assert!(deaths.iter().all(|trigger| {
        trigger.attachment_trigger.as_ref().is_some_and(|grant| {
            grant.grantor == source && grant.recipient == source && grant.static_origin.is_some()
        })
    }));
    order_triggers(&mut root);
    settle(&mut root);
    assert_eq!(root.state.players[player.index()].life, STARTING_LIFE + 2);
    assert_eq!(root.state.players[opponent.index()].life, STARTING_LIFE - 2);
}

#[test]
fn sacrificing_the_last_cleric_pays_the_ability_and_queues_its_death_trigger() {
    let definition = named("Soul-Guide Lantern");
    let _rules = fixture_rules::activate(&[(definition, &CLERIC_DEATH_GRANT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let observer = spawn(&mut game, player, definition, Zone::Battlefield);
    let cleric = put(&mut game, player, "Inspiring Overseer", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Inspiring Overseer",
        Zone::Battlefield,
    );
    act(
        &mut game,
        Action::AnnounceActivate {
            card: observer,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let enemy_ref = game.object_ref(enemy);
    reject(
        &mut game,
        Action::ChooseAdditionalCost { object: enemy_ref },
    );
    let cleric_ref = game.object_ref(cleric);
    act(
        &mut game,
        Action::ChooseAdditionalCost { object: cleric_ref },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(cleric).zone, Zone::Graveyard);
    assert!(game.object_view(observer).tapped);
    assert_eq!(triggered_by(&game, observer).len(), 1);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 1);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 1
    );
}
