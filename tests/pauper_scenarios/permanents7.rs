use super::permanents::play;
use crate::flows::apply_raw_and_index;
use crate::support::*;
use rustmage_core::{cards::CounterKind, engine::*};

#[test]
fn sinking_feeling_places_the_minus_counter_as_a_cost_on_the_bearer() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let id = play(&mut g, "Sinking Feeling", Some(Target::Card(bearer)));
    g.state.objects[bearer as usize].tapped = true;
    g.untap_active_player();
    assert!(g.object_view(bearer).tapped);
    let grantor = g.object_ref(id);
    let action = Action::AnnounceAttachedAbility {
        grantor,
        ability: 0,
    };
    apply_raw_and_index(&mut g, action);
    pay(&mut g);
    assert_eq!(g.counter_count(bearer, CounterKind::MinusOne), 1);
    assert_eq!(g.counter_count(id, CounterKind::MinusOne), 0);
    assert!(g.object_view(bearer).tapped);
    let remove = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, remove, Some(Target::Card(id)));
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(stats(&g, bearer), (2, 2));
    assert!(!g.object_view(bearer).tapped);
    reject(
        &mut g,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
}
