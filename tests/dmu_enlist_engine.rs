//! Enlist is paid during attack declaration and uses exact-object power on resolution.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const ENLIST_BONUS: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::EnlistBonus,
    targets: TargetPlan::NONE,
    program: &[Instruction::ResolveEnlistBonus],
};
const ENLIST: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[ENLIST_BONUS],
    ..CardRules::EMPTY
};
const DOUBLE_ENLIST: CardRules = CardRules {
    keywords: Keywords::VIGILANCE,
    triggers: &[ENLIST_BONUS, ENLIST_BONUS],
    ..ENLIST
};
const ENLIST_WITH_SCRY: CardRules = CardRules {
    triggers: &[
        ENLIST_BONUS,
        TriggeredAbility {
            condition: TriggerCondition::SelfEnlists,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(2)],
        },
    ],
    ..ENLIST
};
const TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerOrPlaneswalkerTax {
            amount: 1,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn enlist(game: &Game, card: CardId) -> Action {
    Action::ChooseEnlist {
        contributor: Some(game.object_ref(card)),
    }
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn enlist_uses_owned_attack_choices_and_excludes_vigilant_attacking_creatures() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DOUBLE_ENLIST)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let eligible = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let sick = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.state.objects[sick as usize].summoning_sick = true;
        declare(&mut game, &[first, second]);
        assert_eq!(
            game.observe(player).enlist_choice.unwrap().attacker.card,
            first
        );
        assert!(game.observe(player.other()).enlist_choice.is_none());
        assert!(!game.state.objects[first as usize].tapped);

        for invalid in [first, second, opposing, sick] {
            let choice = enlist(&game, invalid);
            reject(&mut game, choice);
        }
        let mut stale = game.object_ref(eligible);
        stale.generation += 1;
        reject(
            &mut game,
            Action::ChooseEnlist {
                contributor: Some(stale),
            },
        );
        let proof = game.snapshot();
        let choice = enlist(&game, eligible);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &choice)
            .unwrap();
        let mut raw = game.clone();
        act(&mut raw, choice.clone());
        let revision = game.revision();
        game.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());
        reject(&mut raw, choice);
        game.restore(&proof).unwrap();

        for _ in 0..3 {
            act(&mut raw, Action::ChooseEnlist { contributor: None });
        }
        assert!(raw.state.objects[eligible as usize].tapped);
        assert_eq!(stats(&raw, first), (2, 2));
        resolve_top(&mut raw);
        assert_eq!(stats(&raw, first), (4, 2));
        assert_eq!(stats(&raw, second), (2, 2));

        for _ in 0..4 {
            act(&mut game, Action::ChooseEnlist { contributor: None });
        }
        assert!(!game.state.objects[eligible as usize].tapped);
        assert!(game.state.stack.is_empty());
    }
}

#[test]
fn enlist_reads_current_power_or_latest_departure_power() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ENLIST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let contributor = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    declare(&mut game, &[attacker]);
    let choice = enlist(&game, contributor);
    act(&mut game, choice);
    cast(&mut game, growth, Some(Target::Card(contributor)));
    resolve_top(&mut game);
    assert_eq!(stats(&game, contributor), (5, 5));

    let mut gone = game.clone();
    gone.move_object(contributor, Zone::Graveyard);
    gone.move_object(contributor, Zone::Battlefield);
    assert_eq!(stats(&gone, contributor), (2, 2));
    resolve_top(&mut gone);
    assert_eq!(stats(&gone, attacker), (7, 2));

    let mut phased = game.clone();
    phased.phase_out_batch(&[contributor]);
    resolve_top(&mut phased);
    assert_eq!(stats(&phased, attacker), (7, 2));

    game.state.objects[contributor as usize].growth.power = -3;
    resolve_top(&mut game);
    assert_eq!(stats(&game, attacker), (1, 2));
}

#[test]
fn enlist_has_its_own_trigger_and_queues_the_guardians_independent_scry() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ENLIST_WITH_SCRY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let contributor = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[contributor as usize].summoning_sick = true;
    game.state.objects[contributor as usize].gained_keywords =
        Keywords::HASTE.union(Keywords::DEFENDER);
    declare(&mut game, &[attacker]);
    let choice = enlist(&game, contributor);
    act(&mut game, choice);
    assert!(game.state.objects[contributor as usize].tapped);
    assert_eq!(game.state.ordering_triggers.len(), 2);
    let power = game
        .state
        .ordering_triggers
        .iter()
        .find(|item| item.kind == StackKind::TriggeredAbility { ability: 0 })
        .unwrap()
        .id;
    act(&mut game, Action::PutTrigger { id: power });
    resolve_top(&mut game);
    assert!(game.observe(player).library_choice.is_some());
    assert!(game.observe(player.other()).library_choice.is_none());
    assert_eq!(stats(&game, attacker), (2, 2));
}

#[test]
fn attack_tax_cannot_tap_the_enlisted_mana_creature_and_abort_rewinds_taps() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ENLIST), (bear, &TAX)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let spare = put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let mut only_elf = game.clone();
    only_elf.move_object(spare, Zone::Graveyard);
    declare(&mut only_elf, &[attacker]);
    let choice = enlist(&only_elf, elf);
    reject(&mut only_elf, choice);

    declare(&mut game, &[attacker]);
    let choice = enlist(&game, elf);
    act(&mut game, choice);
    assert!(game.observe(player).attack_payment.is_some());
    assert!(game.state.objects[attacker as usize].tapped);
    assert!(!game.state.objects[elf as usize].tapped);
    let actions = game.legal_actions();
    assert!(
        !actions
            .iter()
            .any(|a| matches!(a, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == elf))
    );
    assert!(actions.contains(&Action::TapMana { card: spare }));

    let mut abort = game.clone();
    act(&mut abort, Action::AbortAttackPayment);
    assert!(!abort.state.objects[attacker as usize].tapped);
    assert!(!abort.state.objects[elf as usize].tapped);
    assert!(abort.state.pending_triggers.is_empty());
    assert_eq!(abort.state.pending, Pending::Attackers);

    act(&mut game, Action::TapMana { card: spare });
    let mut control_changed = game.clone();
    control_changed.change_controller(control_changed.object_ref(attacker), player.other());
    choose(&mut control_changed, |a| {
        matches!(a, Action::PayAttackCost { .. })
    });
    assert_eq!(
        control_changed.state.stack.last().unwrap().controller,
        player.other()
    );

    choose(&mut game, |a| matches!(a, Action::PayAttackCost { .. }));
    assert!(game.state.objects[elf as usize].tapped);
    resolve_top(&mut game);
    assert_eq!(stats(&game, attacker), (3, 2));
}
