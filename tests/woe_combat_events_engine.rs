//! Blocking pairs and newly blocked attackers are separate historical events.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PAIR_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageToEventObject {
            amount: AmountValue::Fixed(1),
            remember_subtype: None,
        }],
    }],
    ..CardRules::EMPTY
};

const LIFELINK_PAIR_OBSERVER: CardRules = CardRules {
    keywords: Keywords::LIFELINK,
    ..PAIR_OBSERVER
};

const RAT_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeBecomesBlocked("Rat"),
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Entering, 2, 0)],
    }],
    ..CardRules::EMPTY
};

const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn declare_blocks(game: &mut Game, attacker: CardId, blockers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Blockers);
    for &blocker in blockers {
        act(game, Action::Block { blocker, attacker });
    }
    act(game, Action::FinishBlockers);
}

fn announce_triggers(game: &mut Game) {
    for _ in 0..4 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("more block triggers than expected");
}

#[test]
fn each_blocking_pair_deals_damage_only_to_its_original_incarnation() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &PAIR_OBSERVER),
        (Card::from_name("Giant Growth").unwrap(), &BLINK),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let slinger = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let stay = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let blink = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let old_blink = game.object_ref(blink);
        let spell = put(&mut game, player, "Giant Growth", Zone::Hand);
        let forest = put(&mut game, player, "Forest", Zone::Battlefield);

        declare_blocks(&mut game, slinger, &[stay, blink]);
        announce_triggers(&mut game);
        assert_eq!(game.state.stack.len(), 2);
        act(&mut game, Action::TapMana { card: forest });
        cast(&mut game, spell, Some(Target::Card(blink)));
        settle(&mut game);
        assert_ne!(game.object_ref(blink), old_blink);
        assert_eq!(game.object_view(stay).damage, 1);
        assert_eq!(game.object_view(blink).damage, 0);

        let mut defending = scenario(player);
        let attacker = put(&mut defending, player, "Bear Cub", Zone::Battlefield);
        let slinger = put(
            &mut defending,
            player.other(),
            "Hill Giant",
            Zone::Battlefield,
        );
        declare_blocks(&mut defending, attacker, &[slinger]);
        announce_triggers(&mut defending);
        settle(&mut defending);
        assert_eq!(defending.object_view(attacker).damage, 1);
    }
}

#[test]
fn removing_an_animation_in_response_leaves_no_damage_event() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LIFELINK_PAIR_OBSERVER)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let artifact = put(&mut game, player, "Nutrient Block", Zone::Battlefield);
    let animation = put(&mut game, player, "Puppet Crafting", Zone::Hand);
    let disenchant = put(&mut game, player, "Disenchant", Zone::Hand);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let slinger = put(&mut game, defender, "Hill Giant", Zone::Battlefield);

    cast(&mut game, animation, Some(Target::Card(artifact)));
    settle(&mut game);
    let animated = game.object_view(artifact);
    assert_eq!(animated.kinds, 1 | 16);
    declare_blocks(&mut game, artifact, &[slinger]);
    announce_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 1);

    let life = game.state.players[defender.index()].life;
    let mut still_creature = game.clone();
    settle(&mut still_creature);
    assert_eq!(still_creature.object_view(artifact).damage, 1);
    assert_eq!(
        still_creature.state.players[defender.index()].life,
        life + 1
    );

    act(&mut game, Action::TapMana { card: plains });
    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, disenchant, Some(Target::Card(animation)));
    settle(&mut game);
    assert_eq!(game.object_view(animation).zone, Zone::Graveyard);
    let object = game.object_view(artifact);
    assert_eq!(object.reference, animated.reference);
    assert_eq!(object.zone, Zone::Battlefield);
    assert_eq!(object.kinds, 16);
    assert!(!object.damaged_this_turn);
    assert!(!game.object_view(slinger).dealt_damage_this_turn);
    assert_eq!(game.state.players[defender.index()].life, life);
}

#[test]
fn a_rat_blocked_by_two_creatures_becomes_blocked_once() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RAT_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let rat = put(&mut game, player, "Voracious Vermin", Zone::Battlefield);
    let first = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let base = game.object_view(rat).power;

    declare_blocks(&mut game, rat, &[first, second]);
    announce_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.object_view(rat).power, base + 2);
}

const JOINT_BLOCK_PAIR_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageToEventObjectAndController {
            permanent: 3,
            controller: 3,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn one_block_pair_deals_creature_and_controller_damage_in_one_lifelink_event() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &JOINT_BLOCK_PAIR_DAMAGE)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let pridemate = put(&mut game, player, "Ajani's Pridemate", Zone::Battlefield);
    let blocker = put(&mut game, defender, "Serra Angel", Zone::Battlefield);
    declare_blocks(&mut game, source, &[blocker]);
    announce_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    announce_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(blocker).damage, 3);
    assert_eq!(game.state.players[defender.index()].life, 17);
    assert_eq!(game.state.players[player.index()].life, 26);
    assert_eq!(game.counter_count(pridemate, CounterKind::PlusOne), 1);
}

#[test]
fn the_block_pair_controller_takes_damage_when_the_creature_hit_cannot_land() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &JOINT_BLOCK_PAIR_DAMAGE)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, defender, "Serra Angel", Zone::Battlefield);
    let exact = game.object_ref(blocker);
    declare_blocks(&mut game, source, &[blocker]);
    announce_triggers(&mut game);

    let mut shielded = game.clone();
    shielded.add_counter(blocker, CounterKind::Shield, 1);
    settle(&mut shielded);
    assert_eq!(shielded.object_view(blocker).damage, 0);
    assert_eq!(shielded.counter_count(blocker, CounterKind::Shield), 0);
    assert_eq!(shielded.state.players[defender.index()].life, 17);
    assert_eq!(shielded.state.players[player.index()].life, 23);

    game.change_controller(exact, player);
    game.move_object(blocker, Zone::Exile);
    game.move_object(blocker, Zone::Battlefield);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert_ne!(game.object_ref(blocker), exact);
    assert_eq!(game.object_view(blocker).damage, 0);
    assert_eq!(game.state.players[defender.index()].life, 20);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[player.index()].life_lost_this_turn, 3);
    assert_eq!(game.state.players[player.index()].life_gained_this_turn, 3);
}
