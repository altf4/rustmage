//! Combat damage cohorts, additional loyalty use, and exact combat locks.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LOCK: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    targets: TargetPlan::Single(TargetSpec {
        rule: TargetRule::Creature,
        min: 0,
        max: 1,
    }),
    program: &[Instruction::PreventTargetAttackAndBlockUntilNextTurn],
};
const DRAW: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(0),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    ..LOCK
};
const LOYALTY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[LOCK, DRAW],
    ..CardRules::EMPTY
};
const BOUNCE: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureCombatDamagePlayerCohort,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayReturnCombatDamageContributor,
            Instruction::AllowSourceLoyaltyTwiceIfReturned,
        ],
    }],
    ..LOYALTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, controller: Player, card: Card) -> CardId {
    let id = spawn(game, controller, card, Zone::Battlefield);
    game.add_counter(id, CounterKind::Loyalty, 4);
    id
}

fn loyalty_action(card: CardId, ability: u16, target: Option<CardId>) -> Action {
    Action::Activate {
        card,
        ability,
        target: target.map(Target::Card),
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

fn announce(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<CardId>) {
    let direct = loyalty_action(card, ability, target);
    if game.legal_actions().contains(&direct) {
        act(game, direct);
        return;
    }
    act(game, announce(card, ability));
    if let Some(id) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn choose_return(object: ObjectRef) -> Action {
    Action::ChooseEffectObject { object }
}

fn available(game: &Game, card: CardId) -> Option<u8> {
    game.object_view(card).loyalty_uses_with_two_allowed
}

#[test]
fn cohorts_supply_owned_optional_exact_choices_and_a_nonadditive_second_loyalty_use() {
    let source_card = named("Kaito, Cunning Infiltrator");
    let other_card = named("Ajani, Caller of the Pride");
    let _rules = fixture_rules::activate(&[(source_card, &BOUNCE), (other_card, &LOYALTY)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        game.state.players[opponent.index()].life = 40;
        let source = walker(&mut game, player, source_card);
        let other = walker(&mut game, player, other_card);
        let enemy_walker = walker(&mut game, opponent, other_card);
        let first = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        let normal = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let stale = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let attacks_walker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let attacks_battle = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let siege = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
        game.add_counter(siege, CounterKind::Defense, 8);
        let battle = game.object_ref(siege);
        game.set_battle_protector(battle, opponent);
        let spectator = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        let [first, normal, stale, attacks_walker, spectator] =
            [first, normal, stale, attacks_walker, spectator].map(|id| game.object_ref(id));
        game.change_controller(normal, player);
        game.state.objects[normal.card as usize].summoning_sick = false;
        game.state.objects[first.card as usize].gained_keywords = Keywords::FIRST_STRIKE;
        game.state.objects[normal.card as usize].gained_keywords = Keywords::HEXPROOF;

        activate(&mut game, source, 1, None);
        settle(&mut game);
        reject(&mut game, announce(source, 1));
        activate(&mut game, other, 1, None);
        settle(&mut game);
        assert_eq!(game.hand_count(player), 2);

        attackers(&mut game);
        for object in [first, normal, stale] {
            act(&mut game, Action::Attack { card: object.card });
        }
        let defender = game.object_ref(enemy_walker);
        act(
            &mut game,
            Action::AttackPlaneswalker {
                card: attacks_walker.card,
                defender,
            },
        );
        act(
            &mut game,
            Action::AttackBattle {
                card: attacks_battle,
                defender: battle,
            },
        );
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::FirstStrikeDamage);
        assert_eq!(game.state.stack.len(), 1);
        pass_pair(&mut game);
        reject(&mut game, choose_return(normal));
        let choice = choose_return(first);
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &choice)
            .unwrap();
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        act(&mut game, choice);
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(available(&game, source), Some(1));
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, Action::ChooseOptional { accept: false });
        assert_eq!(available(&indexed, source), None);
        assert_eq!(indexed.object_view(first.card).zone, Zone::Battlefield);
        assert_eq!(game.object_view(first.card).zone, Zone::Hand);

        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::CombatDamage);
        assert_eq!(game.counter_count(siege, CounterKind::Defense), 5);
        assert_eq!(game.state.stack.len(), 1);
        assert!(game.state.ordering_triggers.is_empty());
        assert_eq!(
            game.state
                .stack
                .last()
                .unwrap()
                .damage_event
                .unwrap()
                .amount,
            4
        );
        game.move_object(stale.card, Zone::Hand);
        game.move_object(stale.card, Zone::Battlefield);
        game.change_controller(normal, opponent);
        pass_pair(&mut game);
        reject(&mut game, choose_return(stale));
        let returned = game.object_ref(stale.card);
        reject(&mut game, choose_return(returned));
        reject(&mut game, choose_return(spectator));
        reject(&mut game, choose_return(attacks_walker));
        act(&mut game, choose_return(normal));
        assert_eq!(game.object_view(normal.card).zone, Zone::Hand);
        assert_eq!(game.hand_count(opponent), 1);
        assert_eq!(available(&game, source), Some(1));
        assert_eq!(available(&game, other), None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::Main2);

        activate(&mut game, source, 1, None);
        settle(&mut game);
        assert_eq!(game.hand_count(player), 4);
        assert_eq!(available(&game, source), Some(2));
        reject(&mut game, announce(source, 1));
        reject(&mut game, announce(other, 1));

        game.move_object(source, Zone::Exile);
        game.move_object(source, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 4);
        assert_eq!(available(&game, source), None);
        activate(&mut game, source, 1, None);
        settle(&mut game);
        reject(&mut game, announce(source, 1));
    }
}

#[test]
fn target_cannot_attack_or_block_through_the_next_opposing_turn_even_after_source_leaves() {
    let source_card = named("Kaito, Cunning Infiltrator");
    let _rules = fixture_rules::activate(&[(source_card, &LOYALTY)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = walker(&mut game, player, source_card);
        let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let mut untargeted = game.clone();
        activate(&mut untargeted, source, 0, None);
        settle(&mut untargeted);
        assert_eq!(untargeted.counter_count(source, CounterKind::Loyalty), 5);
        assert!(untargeted.can_be_blocker(creature));

        activate(&mut game, source, 0, Some(creature));
        game.move_object(source, Zone::Graveyard);
        settle(&mut game);

        let root = game.snapshot();
        let mut blinked = game.clone();
        blinked.move_object(creature, Zone::Exile);
        blinked.move_object(creature, Zone::Battlefield);
        assert!(blinked.can_be_blocker(creature));
        game.restore(&root).unwrap();

        attackers(&mut game);
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        reject(
            &mut game,
            Action::Block {
                blocker: creature,
                attacker,
            },
        );
        assert!(game.legal_actions().contains(&Action::Block {
            blocker: other,
            attacker
        }));
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        settle(&mut game);

        game.begin_step(Step::End);
        pass_pair(&mut game);
        assert_eq!(game.state.active, opponent);
        attackers(&mut game);
        reject(&mut game, Action::Attack { card: creature });
        assert!(
            game.legal_actions()
                .contains(&Action::Attack { card: other })
        );
        act(&mut game, Action::FinishAttackers);
        // Reach the next actual turn, preserving the original effect deadline.
        game.state.pending = Pending::Priority;
        game.state.priority = opponent;
        game.begin_step(Step::End);
        pass_pair(&mut game);
        assert_eq!(game.state.active, player);

        attackers(&mut game);
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        assert!(game.legal_actions().contains(&Action::Block {
            blocker: creature,
            attacker
        }));
    }
}

#[test]
fn the_second_loyalty_use_follows_the_trigger_controller_after_a_control_change() {
    // An ordinary Jace timing permission lets either seat use loyalty in this
    // same turn, isolating the second-use permission from sorcery timing.
    let definition = named("Jace Reawakened");
    let _rules = fixture_rules::activate(&[(definition, &BOUNCE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = walker(&mut game, player, definition);
        let exact = game.object_ref(source);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.state.players[player.index()].jace_loyalty_anytime = true;
        game.state.players[opponent.index()].jace_loyalty_anytime = true;

        activate(&mut game, source, 1, None);
        settle(&mut game);
        attackers(&mut game);
        act(&mut game, Action::Attack { card: creature });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::CombatDamage);
        assert_eq!(game.state.stack.last().unwrap().controller, player);

        game.record_control(exact, opponent, None);
        assert_eq!(game.object_view(source).controller, opponent);
        pass_pair(&mut game);
        let bounce = choose_return(game.object_ref(creature));
        act(&mut game, bounce);
        assert_eq!(available(&game, source), Some(1));
        let mut allowed = [false; 2];
        allowed[player.index()] = true;
        assert_eq!(
            game.object_view(source).loyalty_twice_allowed_for,
            Some(allowed)
        );

        assert_eq!(game.actor(), Some(player));
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(opponent));
        reject(&mut game, announce(source, 1));

        game.record_control(exact, player, None);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(player));
        activate(&mut game, source, 1, None);
        settle(&mut game);
        assert_eq!(available(&game, source), Some(2));
        reject(&mut game, announce(source, 1));
    }
}
