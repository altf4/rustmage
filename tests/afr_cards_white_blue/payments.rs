use super::*;
use crate::support::{act, cast, choose, put, reject, scenario, settle};
use rustmage::{Keywords, Zone};

fn mana(game: &Game, player: Player) -> u32 {
    game.observe(player).players[player.index()]
        .mana
        .into_iter()
        .sum()
}

#[test]
fn mace_cost_and_dwarfhold_bonus_follow_the_current_bearer() {
    let p = Player::P0;
    let mut game = scenario(p);
    let champion = put(&mut game, p, "Dwarfhold Champion", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mace = put(&mut game, p, "+2 Mace", Zone::Hand);
    cast(&mut game, mace, None);
    settle(&mut game);
    assert_eq!(visible(&game, p, champion).toughness, 1);
    for recipient in [champion, bear] {
        let before = mana(&game, p);
        act(&mut game, activate(mace, 0));
        reject(&mut game, target(enemy));
        act(&mut game, target(recipient));
        finish_announcement(&mut game);
        assert_eq!(before - mana(&game, p), 3);
        reject(&mut game, activate(mace, 0));
        settle(&mut game);
        assert_eq!(
            visible(&game, p, mace).attached_to,
            Some(visible(&game, p, recipient).reference)
        );
        let wearer = visible(&game, p, recipient);
        assert_eq!(
            (wearer.power, wearer.toughness),
            if recipient == champion {
                (5, 5)
            } else {
                (4, 4)
            }
        );
    }
    let former = visible(&game, p, champion);
    assert_eq!((former.power, former.toughness), (3, 1));
}

#[test]
fn paladins_shield_enters_on_the_opponents_turn_and_only_attaches_to_a_friendly_creature() {
    let active = Player::P1;
    let caster = active.other();
    let mut game = scenario(active);
    let friendly = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, active, "Hill Giant", Zone::Battlefield);
    let shield = put(&mut game, caster, "Paladin's Shield", Zone::Hand);
    let mace = put(&mut game, caster, "+2 Mace", Zone::Hand);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(caster));
    reject(&mut game, Action::AnnounceCast { card: mace });
    cast(&mut game, shield, None);
    pass_pair(&mut game);
    reject(&mut game, target(enemy));
    act(&mut game, target(friendly));
    settle(&mut game);
    let protected = visible(&game, caster, friendly);
    assert_eq!((protected.power, protected.toughness), (2, 4));
    assert_eq!(
        visible(&game, caster, shield).attached_to,
        Some(protected.reference)
    );
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(caster));
    reject(&mut game, activate(shield, 0));
}

#[test]
fn monks_tap_cost_and_conjurers_name_restriction_apply_to_the_announced_objects() {
    let p = Player::P1;
    let mut game = scenario(p);
    let monk = put(&mut game, p, "Half-Elf Monk", Zone::Battlefield);
    let first = put(&mut game, p, "Clever Conjurer", Zone::Battlefield);
    let second = put(&mut game, p, "Clever Conjurer", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(
        visible(&game, p, monk)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    let before = mana(&game, p);
    act(&mut game, activate(monk, 0));
    act(&mut game, target(enemy));
    finish_announcement(&mut game);
    assert_eq!(before - mana(&game, p), 2);
    assert!(visible(&game, p, monk).tapped);
    reject(&mut game, activate(first, 0));
    settle(&mut game);
    assert!(visible(&game, p, enemy).tapped);
    for (conjurer, recipient) in [(first, enemy), (second, monk)] {
        act(&mut game, activate(conjurer, 0));
        reject(&mut game, target(first));
        reject(&mut game, target(second));
        act(&mut game, target(recipient));
        finish_announcement(&mut game);
        settle(&mut game);
        assert!(!visible(&game, p, recipient).tapped);
        assert!(visible(&game, p, conjurer).tapped);
    }
}

#[test]
fn ward_payments_branch_independently_and_counter_only_the_related_spell() {
    let caster = Player::P0;
    for (name, price) in [("Rimeshield Frost Giant", 3), ("Iymrith, Desert Doom", 4)] {
        let mut game = scenario(caster);
        let defender = put(&mut game, caster.other(), name, Zone::Battlefield);
        let bounce = put(&mut game, caster, "Unsummon", Zone::Hand);
        cast(&mut game, bounce, Some(Target::Card(defender)));
        assert_eq!(game.observe(caster).stack.len(), 2);
        pass_pair(&mut game);
        assert_eq!(
            game.observe(caster)
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            price
        );
        let save = game.snapshot();
        let mut paid = game.clone();
        let mut indexed = game.clone();
        let action = Action::DeclineResolutionMana;
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed
            .apply_index(caster, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert_eq!(visible(&game, caster, defender).zone, Zone::Battlefield);
        assert_eq!(visible(&game, caster, bounce).zone, Zone::Graveyard);
        let before = mana(&paid, caster);
        choose(&mut paid, |a| matches!(a, Action::PayResolutionMana { .. }));
        settle(&mut paid);
        assert_eq!(before - mana(&paid, caster), u32::from(price));
        assert_eq!(visible(&paid, caster.other(), defender).zone, Zone::Hand);
        indexed.restore(&save).unwrap();
        assert_eq!(indexed.snapshot(), save);
    }
}
