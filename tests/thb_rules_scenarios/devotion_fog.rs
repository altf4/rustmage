//! Combat prevention checks the damage source's live enchantments and types.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const FOG: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventCombatDamageExceptEnchantedOrEnchantmentCreaturesThisTurn],
    ),
    ..CardRules::EMPTY
};

fn hit(game: &mut Game, source: CardId, target: Target, combat: bool, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target,
        amount: 1,
        combat,
        preventable,
    }]);
    game.advance_replacements(true);
}

#[test]
fn auras_and_enchantment_creatures_bypass_prevention_from_either_side_until_cleanup() {
    let _scope = fixture_rules::activate(&[(Card::Shock, &FOG)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enchantment = put(&mut g, p, "Spirited Companion", Zone::Battlefield);
    let boots = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    g.state.objects[boots as usize].attached_to = Some(g.object_ref(attacker));
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    hit(&mut g, attacker, Target::Player(p), true, true);
    assert_eq!(g.state.players[p.index()].life, 20);
    hit(&mut g, host, Target::Card(attacker), true, true);
    hit(&mut g, enchantment, Target::Card(attacker), true, true);
    assert_eq!(g.object_view(attacker).damage, 1);
    let aura = put(&mut g, p, "Ethereal Armor", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(attacker));
    hit(&mut g, attacker, Target::Player(p), true, true);
    g.move_object(aura, Zone::Graveyard);
    hit(&mut g, attacker, Target::Player(p), true, true);
    assert_eq!(g.state.players[p.index()].life, 19);
    hit(&mut g, attacker, Target::Player(p), false, true);
    hit(&mut g, attacker, Target::Player(p), true, false);
    assert_eq!(g.state.players[p.index()].life, 17);
    g.finish_cleanup();
    hit(&mut g, attacker, Target::Player(p), true, true);
    assert_eq!(g.state.players[p.index()].life, 16);
}
