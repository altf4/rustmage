use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn the_wearer_owns_each_static_combat_damage_grant_at_the_moment_damage_is_dealt() {
    let owner = Player::P0;
    let mut base = scenario(owner);
    let a = put(&mut base, owner, "Quintessential Katana", Zone::Battlefield);
    let b = put(&mut base, owner, "Quintessential Katana", Zone::Battlefield);
    let wearer = put(&mut base, owner.other(), "Hill Giant", Zone::Battlefield);
    let foe = put(&mut base, owner, "Bear Cub", Zone::Battlefield);
    let recipient = base.object_ref(wearer);
    for id in [a, b] {
        base.state.objects[id as usize].attached_to = Some(recipient);
    }
    for removed in [false, true] {
        let mut g = base.clone();
        g.state.objects[wearer as usize].tapped = true;
        if removed {
            g.move_object(b, Zone::Graveyard);
        }
        let source = g.damage_source(wearer);
        g.apply_damage_batch(&[
            DamageEvent {
                source,
                target: Target::Card(foe),
                amount: 1,
                combat: true,
                preventable: true,
            },
            DamageEvent {
                source,
                target: Target::Player(owner),
                amount: 1,
                combat: true,
                preventable: true,
            },
        ]);
        let expected = if removed { 1 } else { 2 };
        assert_eq!(g.state.pending_triggers.len(), expected);
        assert!(g.state.pending_triggers.iter().all(
            |t| t.controller == owner.other() && t.source.as_ref().unwrap().object == recipient
        ));
        g.move_object(a, Zone::Graveyard);
        g.prepare_triggers();
        while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |act| matches!(act, Action::PutTrigger { .. }));
        }
        settle(&mut g);
        assert!(!g.object_view(wearer).tapped);
        assert_eq!(
            g.state.players[owner.other().index()].life,
            20 + 2 * expected as i128
        );
        assert_eq!(g.state.players[owner.index()].life, 19);
    }
}
