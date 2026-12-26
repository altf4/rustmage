use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DOUBLE_WIZARD: ReplacementSpec = ReplacementSpec::DoubleControlledSubtypeDamage("Wizard");
const DOUBLER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE_WIZARD)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE_WIZARD],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DEALER: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    keywords: Keywords::LIFELINK.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::Damage(2)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn pass_priority(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn subtype_doubler_uses_the_dealers_control_and_last_known_characteristics() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Short Bow").unwrap(), &DOUBLER),
        (Card::from_name("Ghitu Lavarunner").unwrap(), &DEALER),
        (Card::from_name("Grizzly Bears").unwrap(), &DEALER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    for (name, controller, leaves, expected) in [
        ("Ghitu Lavarunner", player, true, 4),
        ("Ghitu Lavarunner", opponent, false, 2),
        ("Grizzly Bears", player, false, 2),
    ] {
        let mut game = scenario(player);
        put(&mut game, player, "Short Bow", Zone::Battlefield);
        let dealer = put(&mut game, opponent, name, Zone::Battlefield);
        if controller == player {
            game.change_controller(game.object_ref(dealer), player);
        } else {
            act(&mut game, Action::Pass);
        }
        let permanent = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        game.state.objects[permanent as usize].growth.toughness = 3;
        let target = if leaves {
            Target::Card(permanent)
        } else {
            Target::Player(controller.other())
        };
        choose(&mut game, |action| {
            matches!(action, Action::Activate { card, ability: 0, target: Some(found), .. }
                if *card == dealer && *found == target)
        });
        if leaves {
            act(&mut game, Action::Pass);
            let bounce = put(&mut game, opponent, "Unsummon", Zone::Hand);
            cast(&mut game, bounce, Some(Target::Card(dealer)));
        }
        settle(&mut game);
        assert_eq!(game.state.players[controller.index()].life, 20 + expected);
        if leaves {
            assert_eq!(game.object_view(dealer).zone, Zone::Hand);
            assert_eq!(game.object_view(dealer).controller, opponent);
            assert_eq!(game.object_view(permanent).damage, expected);
        } else {
            assert_eq!(
                game.state.players[controller.other().index()].life,
                20 - expected
            );
        }
    }
}

#[test]
fn combat_damage_is_assigned_before_doubling_each_wizard_packet() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Short Bow").unwrap(), &DOUBLER),
        (Card::from_name("Ghitu Lavarunner").unwrap(), &DEALER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    let attacker = put(&mut game, player, "Ghitu Lavarunner", Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    pass_priority(&mut game);
    pass_priority(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_priority(&mut game);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    pass_priority(&mut game);
    let range = game.damage_assignment_range().unwrap();
    assert_eq!(
        (range.target, range.minimum, range.maximum),
        (Target::Card(blocker), 2, 4)
    );
    act(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 2,
        },
    );
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 16);
    assert_eq!(game.state.players[player.index()].life, 28);
}

const ASSIGNMENT_GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCombatDamageAsUnblocked {
            excluded_subtype: Some("Human"),
        }],
    }],
    ..CardRules::EMPTY
};

const STRIKER: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    keywords: Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};

const PLAIN_ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    ..CardRules::EMPTY
};

fn declare_single_block(game: &mut Game, attack: Action, attacker: CardId, blocker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, attack);
    act(game, Action::FinishAttackers);
    pass_priority(game);
    act(game, Action::Block { blocker, attacker });
    act(game, Action::FinishBlockers);
}

#[test]
fn as_unblocked_assignment_is_owned_per_strike_and_honors_the_battle_defender() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Short Bow").unwrap(), &ASSIGNMENT_GRANT),
        (Card::GrizzlyBears, &STRIKER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let grantor = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 12);
    let defender = game.object_ref(battle);
    game.set_battle_protector(defender, opponent);
    declare_single_block(
        &mut game,
        Action::AttackBattle {
            card: attacker,
            defender,
        },
        attacker,
        blocker,
    );
    pass_priority(&mut game);
    assert_eq!(game.state.step, Step::FirstStrikeDamage);
    let source = game.object_ref(attacker);
    let choose_route = |accept| Action::ChooseDamageAsUnblocked { source, accept };
    let ordinary = Action::AssignDamage {
        target: Target::Card(blocker),
        amount: 2,
    };
    assert!(game.state.attackers[0].blocked);
    assert_eq!(game.observe(player).damage_source, Some(attacker));
    assert_eq!(game.observe(opponent).damage_source, None);
    assert!(game.damage_assignment_range().is_none());
    reject(&mut game, ordinary.clone());
    let wrong_source = game.object_ref(blocker);
    reject(
        &mut game,
        Action::ChooseDamageAsUnblocked {
            source: wrong_source,
            accept: true,
        },
    );

    let snapshot = game.snapshot();
    let revision = game.revision();
    let as_unblocked = choose_route(true);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &as_unblocked)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, as_unblocked);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert!(game.state.attackers[0].blocked);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 8);
    assert_eq!(game.object_view(blocker).damage, 0);
    assert_eq!(game.object_view(attacker).damage, 0);
    indexed.restore(&snapshot).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );

    let mut removed = game.clone();
    for _ in 0..2 {
        let card = put(&mut removed, player, "Plains", Zone::Battlefield);
        act(&mut removed, Action::TapMana { card });
    }
    let removal = put(&mut removed, player, "Disenchant", Zone::Hand);
    cast(&mut removed, removal, Some(Target::Card(grantor)));
    settle(&mut removed);
    pass_priority(&mut removed);
    reject(&mut removed, choose_route(true));
    assert_eq!(removed.damage_assignment_range().unwrap().minimum, 2);

    pass_priority(&mut game);
    assert_eq!(game.state.step, Step::CombatDamage);
    let mut bypass = game.clone();
    act(&mut bypass, choose_route(true));
    assert_eq!(bypass.counter_count(battle, CounterKind::Defense), 4);
    assert_eq!(bypass.object_view(attacker).damage, 2);
    assert_eq!(bypass.object_view(blocker).damage, 0);
    assert!(bypass.state.attackers[0].blocked);

    act(&mut game, choose_route(false));
    let range = game.damage_assignment_range().unwrap();
    assert_eq!(
        (range.source, range.target, range.minimum, range.maximum),
        (source, Target::Card(blocker), 2, 4)
    );
    act(&mut game, ordinary);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 6);
    assert_eq!(game.state.players[opponent.index()].life, 20);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(attacker).damage, 2);
    assert!(game.state.attackers[0].blocked);
}

#[test]
fn as_unblocked_assignment_checks_live_subtype_and_allows_a_departed_blocker() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Short Bow").unwrap(), &ASSIGNMENT_GRANT),
        (Card::GrizzlyBears, &PLAIN_ATTACKER),
        (
            Card::from_name("Ghitu Lavarunner").unwrap(),
            &PLAIN_ATTACKER,
        ),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    for (name, grant_controller, qualifies) in [
        ("Grizzly Bears", player, true),
        ("Ghitu Lavarunner", player, false),
        ("Grizzly Bears", opponent, false),
    ] {
        let mut game = scenario(player);
        put(&mut game, grant_controller, "Short Bow", Zone::Battlefield);
        let attacker = put(&mut game, player, name, Zone::Battlefield);
        let blocker = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        declare_single_block(
            &mut game,
            Action::Attack { card: attacker },
            attacker,
            blocker,
        );
        let island = put(&mut game, player, "Island", Zone::Battlefield);
        act(&mut game, Action::TapMana { card: island });
        let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
        cast(&mut game, bounce, Some(Target::Card(blocker)));
        settle(&mut game);
        assert_eq!(game.object_view(blocker).zone, Zone::Hand);
        assert!(game.state.attackers[0].blocked);
        pass_priority(&mut game);
        let source = game.object_ref(attacker);
        let accept = Action::ChooseDamageAsUnblocked {
            source,
            accept: true,
        };
        if qualifies {
            let mut decline = game.clone();
            act(
                &mut decline,
                Action::ChooseDamageAsUnblocked {
                    source,
                    accept: false,
                },
            );
            assert_eq!(decline.state.players[opponent.index()].life, 20);
            act(&mut game, accept);
            assert_eq!(game.state.players[opponent.index()].life, 16);
        } else {
            reject(&mut game, accept);
            assert_eq!(game.state.players[opponent.index()].life, 20);
        }
        assert!(game.state.attackers[0].blocked);
    }
}

#[test]
fn entrant_subtype_damage_checks_the_exact_recipient_after_prevention_and_redirection() {
    use rustmage_core::engine::characteristic_layers::AnimationTypeMode;

    const DEALER: CardRules = CardRules {
        effect: Effect::Creature(2, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::OtherCreatureEntersYou,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DamageToEventObjectRememberSubtype {
                    amount: 2,
                    subtype: "Dinosaur",
                },
                Instruction::IfDealtDamageToRememberedPermanent { skip: 1 },
                Instruction::Grow {
                    subject: Subject::Source,
                    power: 2,
                    toughness: 0,
                },
            ],
        }],
        ..CardRules::EMPTY
    };
    const REDIRECT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberPermanents {
                        require_battlefield_source: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        source_only: false,
                        kinds: 1,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                        keywords: Keywords::NONE,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::RedirectControlledCreatureDamageToRememberedUntilNextTurn,
            ],
        ),
        ..CardRules::EMPTY
    };

    let dealer = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(dealer, &DEALER), (Card::Shock, &REDIRECT)]);
    let player = Player::P0;
    for (entrant, type_change, prevent, redirect, expected_damage, expected_power) in [
        ("Pugnacious Hammerskull", None, false, false, 2, 4),
        ("Pugnacious Hammerskull", None, true, false, 0, 2),
        ("Pugnacious Hammerskull", None, false, true, 0, 4),
        (
            "Pugnacious Hammerskull",
            Some(&["Giant"][..]),
            false,
            false,
            2,
            2,
        ),
        ("Hill Giant", Some(&["Dinosaur"][..]), false, false, 2, 4),
        ("Hill Giant", None, false, false, 2, 2),
    ] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, dealer, Zone::Battlefield);
        let other_dinosaur = put(
            &mut game,
            player,
            "Pugnacious Hammerskull",
            Zone::Battlefield,
        );
        if redirect {
            let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
            cast(&mut game, spell, None);
            pass_priority(&mut game);
            let object = game.object_ref(other_dinosaur);
            act(&mut game, Action::ChooseEffectObject { object });
            settle(&mut game);
        }
        let entered = put(&mut game, player, entrant, Zone::Hand);
        cast(&mut game, entered, None);
        pass_priority(&mut game);
        let exact = game.object_ref(entered);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.source.unwrap().id, source);
        assert!(trigger.targets.is_empty());
        assert_eq!(trigger.event_object.as_ref().unwrap().object, exact);
        if let Some(creature_types) = type_change {
            game.change_object_form(
                exact,
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(creature_types),
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                AnimationTypeMode::PreserveCardTypes,
            );
        }
        if prevent {
            game.state.objects[entered as usize].gained_keywords = Keywords::PROTECTION_RED;
        }

        // Both action entry points resume the exact, replacement-modified receipt.
        act(&mut game, Action::Pass);
        let mut indexed = game.clone();
        let pass = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        indexed
            .apply_index(indexed.actor().unwrap(), indexed.revision(), pass)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert_eq!(game.object_view(entered).damage, expected_damage);
        assert_eq!(
            game.object_view(other_dinosaur).damage,
            if redirect { 2 } else { 0 }
        );
        assert_eq!(stats(&game, source), (expected_power, 3));
    }
}
