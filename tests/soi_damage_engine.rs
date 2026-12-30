//! Positive creature-damage receipts, separate incoming damage replacements
//! and optional retaliation against the damage source's current or last controller.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const BURN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage {
                amount: AmountValue::ChosenX,
                mode: DamageMode::Record(DamageRecord::Creatures),
            },
            Instruction::RemoveKeywordsAndExileDamagedCreaturesIfTheyDie(Keywords::INDESTRUCTIBLE),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const REDIRECT: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::RedirectControlledDamageToSource,
        )],
    }],
    ..CardRules::EMPTY
};
const CASTIGATOR: CardRules = CardRules {
    effect: Effect::Creature(4, 9),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::DoubleDamageToController,
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                1,
                ReplacementSpec::DoubleDamageToSelf,
            )],
        },
    ],
    ..CardRules::EMPTY
};
const ANGEL: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpposingSourceDamagesYouOrControlledPermanent,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::DamagePlayers(PlayerSet::EventObjectController, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn branch(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap();
    let mut fork = game.clone();
    fork.apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), fork.snapshot());
    fork.restore(&saved).unwrap();
    act(&mut fork, action);
    assert_eq!(game.snapshot(), fork.snapshot());
}
fn burn(game: &mut Game, target: Target, value: u32) {
    let actor = game.actor().unwrap();
    let card = put(game, actor, "Banefire", Zone::Hand);
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseX { value });
    act(game, Action::ChooseTarget { target });
    pay(game);
    settle(game);
}

#[test]
fn damage_exile_and_keyword_loss_require_a_positive_hit_to_the_final_creature() {
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Banefire").unwrap(), &BURN),
        (Card::HillGiant, &REDIRECT),
    ]);
    let p = Player::P0;
    let mut root = scenario(p);
    let victim = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    let source = root.object_ref(victim);
    root.grant_keyword_effects(&[victim], source, Keywords::INDESTRUCTIBLE);
    for amount in [0, 2] {
        let mut game = root.clone();
        if amount != 0 {
            game.add_counter(victim, CounterKind::Shield, 1);
        }
        burn(&mut game, Target::Card(victim), amount);
        assert_eq!(game.object_view(victim).damage, 0);
        assert!(game.keywords(victim).contains(Keywords::INDESTRUCTIBLE));
        game.move_object(victim, Zone::Graveyard);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
    let mut lethal = root.clone();
    burn(&mut lethal, Target::Card(victim), 2);
    assert_eq!(lethal.object_view(victim).zone, Zone::Exile);

    let receiver = spawn(&mut root, p.other(), Card::HillGiant, Zone::Battlefield);
    for target in [Target::Card(victim), Target::Player(p.other())] {
        let mut game = root.clone();
        burn(&mut game, target, 1);
        assert_eq!(game.object_view(receiver).damage, 1);
        assert!(!game.keywords(receiver).contains(Keywords::INDESTRUCTIBLE));
        assert!(game.keywords(victim).contains(Keywords::INDESTRUCTIBLE));
        assert_eq!(game.state.players[p.other().index()].life, 20);
        let mut fresh = game.clone();
        fresh.move_object(receiver, Zone::Hand);
        fresh.move_object(receiver, Zone::Battlefield);
        assert!(fresh.keywords(receiver).contains(Keywords::INDESTRUCTIBLE));
        fresh.move_object(receiver, Zone::Graveyard);
        assert_eq!(fresh.object_view(receiver).zone, Zone::Graveyard);
        game.grant_keyword_effects(&[receiver], source, Keywords::INDESTRUCTIBLE);
        assert!(game.keywords(receiver).contains(Keywords::INDESTRUCTIBLE));
        game.move_object(receiver, Zone::Graveyard);
        assert_eq!(game.object_view(receiver).zone, Zone::Exile);
    }
}

#[test]
fn incoming_doublers_check_exact_recipient_and_affected_player_orders_prevention() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &CASTIGATOR)]);
    let p = Player::P1;
    let owner = p.other();
    let mut root = scenario(p);
    let first = spawn(&mut root, owner, Card::HillGiant, Zone::Battlefield);
    let other = put(&mut root, owner, "Colossal Dreadmaw", Zone::Battlefield);
    for (target, damage) in [
        (Target::Card(first), 4),
        (Target::Card(other), 2),
        (Target::Player(p), 2),
        (Target::Player(owner), 4),
    ] {
        let mut game = root.clone();
        let shock = put(&mut game, p, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(target));
        settle(&mut game);
        match target {
            Target::Card(id) => assert_eq!(game.object_view(id).damage, damage),
            Target::Player(player) => {
                assert_eq!(game.state.players[player.index()].life, 20 - damage)
            }
            _ => unreachable!(),
        }
    }
    let mut pair = root.clone();
    let second = spawn(&mut pair, owner, Card::HillGiant, Zone::Battlefield);
    let shock = put(&mut pair, p, "Shock", Zone::Hand);
    cast(&mut pair, shock, Some(Target::Player(owner)));
    pass_pair(&mut pair);
    let choice = |game: &Game, id, ability| Action::ChooseReplacement {
        source: game.object_ref(id),
        ability,
    };
    assert_eq!(pair.actor(), Some(owner));
    assert!(pair.legal_actions().contains(&choice(&pair, second, 0)));
    let wrong = choice(&pair, first, 1);
    reject(&mut pair, wrong);
    let one = choice(&pair, first, 0);
    branch(&mut pair, one);
    settle(&mut pair);
    assert_eq!(pair.state.players[owner.index()].life, 12);
    let prevent = put(
        &mut root,
        owner,
        "Protection of the Hekma",
        Zone::Battlefield,
    );
    let shock = put(&mut root, p, "Shock", Zone::Hand);
    cast(&mut root, shock, Some(Target::Player(owner)));
    pass_pair(&mut root);
    for (id, remaining) in [(first, 17), (prevent, 18)] {
        let mut game = root.clone();
        let choose = choice(&game, id, 0);
        branch(&mut game, choose);
        settle(&mut game);
        assert_eq!(game.state.players[owner.index()].life, remaining);
    }
}

#[test]
fn optional_retaliation_checks_the_exact_dealers_controller_at_resolution() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &ANGEL)]);
    let p = Player::P0;
    let enemy = p.other();
    let mut game = scenario(p);
    let defender = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let dealer = put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
    spawn(&mut game, enemy, Card::HillGiant, Zone::Battlefield);
    let events = [Target::Card(defender), Target::Player(p)].map(|target| DamageEvent {
        source: game.damage_source(dealer),
        target,
        amount: 1,
        preventable: true,
        combat: false,
    });
    game.apply_damage_batch(&events);
    assert!(!game.advance_replacements(false));
    game.state_based_actions();
    game.prepare_triggers();
    assert_eq!(game.state.ordering_triggers.len(), 2);
    game.record_control(game.object_ref(dealer), p, None);
    while !game.state.ordering_triggers.is_empty() {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert!(
        game.state
            .stack
            .iter()
            .all(|item| item.targets.is_empty() && item.event_player == Some(enemy))
    );
    for returns in [false, true] {
        let mut game = game.clone();
        if returns {
            let old = game.object_ref(dealer);
            game.move_object(dealer, Zone::Graveyard);
            game.move_object(dealer, Zone::Battlefield);
            assert_ne!(game.object_ref(dealer), old);
            assert_eq!(game.object_view(dealer).controller, enemy);
        }
        for accept in [true, false] {
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(p));
            branch(&mut game, Action::ChooseOptional { accept });
        }
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 18);
        assert_eq!(game.state.players[enemy.index()].life, 20);
    }
}

#[test]
fn redirect_from_controller_to_same_provider_can_apply_both_printed_replacements() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &CASTIGATOR)]);
    let actor = Player::P1;
    let mut game = scenario(actor);
    let creature = spawn(&mut game, actor, Card::HillGiant, Zone::Battlefield);
    let aura = put(&mut game, actor, "With Great Power . . .", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    let shock = put(&mut game, actor, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(actor)));
    pass_pair(&mut game);
    for (id, expected) in [(aura, 4), (creature, 8)] {
        let mut fork = game.clone();
        branch(
            &mut fork,
            Action::ChooseReplacement {
                source: game.object_ref(id),
                ability: 0,
            },
        );
        settle(&mut fork);
        assert_eq!(fork.state.players[actor.index()].life, 20);
        assert_eq!(fork.object_view(creature).damage, expected);
    }
}

#[test]
fn wide_damage_batches_index_exact_doublers_and_group_opposing_hits_by_recipient() {
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &CASTIGATOR), (Card::GrizzlyBears, &ANGEL)]);
    let actor = Player::P0;
    let defender = actor.other();
    for (providers, width) in [(8, 8), (8, 128), (128, 8), (128, 128)] {
        let mut game = scenario(actor);
        let dealer = put(&mut game, actor, "Colossal Dreadmaw", Zone::Battlefield);
        let source = game.damage_source(dealer);
        let doublers = (0..providers)
            .map(|_| spawn(&mut game, defender, Card::HillGiant, Zone::Battlefield))
            .collect::<Vec<_>>();
        let events = (0..width)
            .map(|_| DamageEvent {
                source,
                target: Target::Card(put(&mut game, defender, "Bear Cub", Zone::Battlefield)),
                amount: 1,
                preventable: true,
                combat: false,
            })
            .collect::<Vec<_>>();
        // Static source scans and candidate filtering must each scale with
        // their own inputs. None of these hits are to the doublers.
        Game::limit_next_legality_check(1024 + 64 * (providers + width));
        assert_eq!(
            game.check_work(|| game.damage_replacement_candidates_exist(&events)),
            Some(false)
        );
        // Both the direct and staged paths must take an independent live
        // sample without rescanning the prohibition providers for every hit.
        for staged in [false, true] {
            Game::limit_next_legality_check(1024 + 64 * (providers + width));
            assert_eq!(
                game.check_work(|| game.sample_damage_prevention(&events, staged).is_none()),
                Some(true),
                "providers {providers}, width {width}, staged {staged}"
            );
        }
        let mut exact = events.clone();
        exact.last_mut().unwrap().target = Target::Card(*doublers.last().unwrap());
        assert!(game.damage_replacement_candidates_exist(&exact));
        game.apply_damage_batch(&exact);
        assert!(!game.advance_replacements(false));
        assert_eq!(game.object_view(*doublers.last().unwrap()).damage, 2);
        assert!(
            doublers[..providers - 1]
                .iter()
                .all(|&id| game.object_view(id).damage == 0)
        );

        let observer = spawn(&mut game, defender, Card::GrizzlyBears, Zone::Battlefield);
        for _ in 0..providers {
            spawn(&mut game, actor, Card::GrizzlyBears, Zone::Battlefield);
        }
        let hits = events
            .iter()
            .rev()
            .chain(&events)
            .copied()
            .collect::<Vec<_>>();
        game.opposing_damage_to_you_or_permanent_triggers(&hits);
        assert_eq!(game.state.pending_triggers.len(), width);
        for (packet, event) in game.state.pending_triggers.iter().zip(&events) {
            assert_eq!(packet.source.unwrap().id, observer);
            let received = packet.damage_received.as_ref().unwrap();
            assert_eq!(Target::Card(received.recipient.card), event.target);
            assert_eq!(received.amount, 2);
        }
    }
}

#[test]
fn final_prevention_observes_live_providers_and_the_dealers_controller_at_the_hit() {
    let p = Player::P0;
    let mut game = scenario(p);
    let ours = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let victim = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[victim as usize].gained_keywords = Keywords::PROTECTION_EVERYTHING;
    let hits = [(ours, true), (theirs, true), (ours, false)].map(|(id, combat)| DamageEvent {
        source: game.damage_source(id),
        target: Target::Card(victim),
        amount: 1,
        preventable: true,
        combat,
    });
    assert_eq!(game.sample_damage_prevention(&hits, false), Some(vec![]));
    game.record_control(game.object_ref(ours), p.other(), None);
    put(&mut game, p, "Questing Beast", Zone::Battlefield);
    assert_eq!(
        game.sample_damage_prevention(&hits, true),
        Some(vec![hits[0]])
    );
    put(&mut game, p.other(), "Frenzied Baloth", Zone::Battlefield);
    assert_eq!(
        game.sample_damage_prevention(&hits, false),
        Some(hits[..2].to_vec())
    );
    put(&mut game, p.other(), "Sunspine Lynx", Zone::Battlefield);
    assert_eq!(game.sample_damage_prevention(&hits, true), None);
}
