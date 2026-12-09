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
