//! Live recipient checks for attachments and effects that replace characteristics.
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const CREATURE_AURA: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
const GROUNDED: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
    })),
    aura: Some(CREATURE_AURA),
    ..CardRules::EMPTY
};

#[test]
fn enchant_without_flying_restricts_untargeted_attachment_and_state_based_actions() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _guard = fixture_rules::activate(&[(aura, &GROUNDED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.object_view(spell).attached_to, Some(g.object_ref(host)));
    g.grant_keyword_effects(&[host], g.object_ref(host), Keywords::FLYING);
    g.state_based_actions();
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert!(!g.aura_can_enchant(aura, p, g.object_ref(host)));
}
