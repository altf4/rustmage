use crate::support::*;
use rustmage_core::engine::*;

#[test]
fn a_live_graveyard_activation_grant_counts_as_an_ability_even_when_unpayable() {
    let p = Player::P0;
    let mut g = scenario(p);
    let sable = put(&mut g, p, "Bronze Sable", Zone::Graveyard);
    assert!(!g.object_has_rules_abilities(sable));
    assert!(!additional_costs::has_craft_activated_ability(&g, sable));
    let provider = put(&mut g, p, "Mishra, Tamer of Mak Fawa", Zone::Battlefield);
    let action = Action::AnnounceGraveyardGrant {
        source: g.object_ref(sable),
        grantor: g.object_ref(provider),
        ability: 0,
    };
    assert!(g.legal_actions().contains(&action));
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, action);
    assert!(g.object_has_rules_abilities(sable));
    assert!(additional_costs::has_craft_activated_ability(&g, sable));
    g.move_object(provider, Zone::Graveyard);
    assert!(!g.object_has_rules_abilities(sable));
    assert!(!additional_costs::has_craft_activated_ability(&g, sable));
}
