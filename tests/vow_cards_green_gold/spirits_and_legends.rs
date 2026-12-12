use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
#[test]
fn brine_comber_and_its_disturb_aura_each_see_entry_and_aura_targeting() {
    let p = Player::P0;
    let mut g = scenario(p);
    let c = enter(&mut g, "Brine Comber");
    let target = Target::Card(c);
    cast_card(&mut g, "Ethereal Armor", Some(target));
    finish(&mut g);
    let spirits = tokens(&g, p, "Spirit");
    assert_eq!(spirits.len(), 2);
    assert!(g.keywords(spirits[0]).contains(Keywords::FLYING));
    g.move_object(c, Zone::Graveyard);
    g.state_based_actions();
    g.prepare_triggers();
    finish(&mut g);
    let action = Action::AnnounceDisturb {
        object: g.object_ref(c),
        flash_surcharge: false,
    };
    act(&mut g, action);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(spirits[0]),
        },
    );
    pay(&mut g);
    finish(&mut g);
    assert_eq!(
        g.object_view(c).card,
        Card::from_name("Brinebound Gift").unwrap()
    );
    assert_eq!(tokens(&g, p, "Spirit").len(), 3);
    cast_card(&mut g, "Ethereal Armor", Some(Target::Card(spirits[0])));
    finish(&mut g);
    assert_eq!(tokens(&g, p, "Spirit").len(), 4);
    g.move_object(c, Zone::Graveyard);
    assert_eq!(g.object_view(c).zone, Zone::Exile);
}
#[test]
fn an_attacking_grolnok_exiles_each_milled_permanent_and_allows_its_owner_to_play_it() {
    let p = Player::P1;
    let mut g = scenario(p);
    let frog = enter(&mut g, "Grolnok, the Omnivore");
    let land = put(&mut g, p, "Island", Zone::Library);
    let bear = put(&mut g, p, "Bear Cub", Zone::Library);
    let shock = put(&mut g, p, "Shock", Zone::Library);
    attackers(&mut g, &[frog]);
    finish(&mut g);
    assert_eq!(g.object_view(shock).zone, Zone::Graveyard);
    for id in [land, bear] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert_eq!(g.counter_count(id, CounterKind::Croak), 1);
    }
    g.state.step = Step::Main2;
    act(&mut g, Action::PlayLand { card: land });
    act(&mut g, Action::AnnounceExile { card: bear });
    pay(&mut g);
    finish(&mut g);
    assert!(g.on_battlefield(land) && g.on_battlefield(bear));
}
#[test]
fn olivia_reanimates_tapped_and_attacking_until_the_returned_creature_lacks_a_legendary_vampire() {
    let p = Player::P1;
    let mut g = scenario(p);
    let olivia = enter(&mut g, "Olivia, Crimson Bride");
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    attackers(&mut g, &[olivia]);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    finish(&mut g);
    assert!(g.object_view(bear).tapped && g.state.attackers.iter().any(|a| a.card == bear));
    g.move_object(olivia, Zone::Hand);
    g.state_based_actions();
    g.prepare_triggers();
    finish(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
}
#[test]
fn runo_reveals_the_returned_card_and_krothuss_copies_another_attacker_by_its_live_types() {
    let p = Player::P0;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Shivan Dragon", Zone::Graveyard);
    let runo = cast_card(&mut g, "Runo Stromkirk", None);
    resolve_one(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(dragon),
        },
    );
    finish(&mut g);
    assert_eq!(g.object_view(dragon).zone, Zone::Library);
    step(&mut g, Step::Upkeep);
    resolve_one(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    finish(&mut g);
    assert_eq!(
        g.object_view(runo).card,
        Card::from_name("Krothuss, Lord of the Deep").unwrap()
    );
    for (name, count) in [("Tolarian Terror", 2), ("Bear Cub", 1)] {
        let mut b = g.clone();
        let other = put(&mut b, p, name, Zone::Battlefield);
        attackers(&mut b, &[runo, other]);
        reject(
            &mut b,
            Action::ChooseTarget {
                target: Target::Card(runo),
            },
        );
        act(
            &mut b,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        finish(&mut b);
        let spawned = b
            .state
            .attackers
            .iter()
            .filter(|a| b.object_view(a.card).is_token())
            .collect::<Vec<_>>();
        assert_eq!(spawned.len(), count);
        assert!(
            spawned
                .iter()
                .all(|a| b.object_view(a.card).card == b.object_view(other).card
                    && b.object_view(a.card).tapped)
        );
    }
}
