//! Printed Midnight Hunt reprints retain their existing identities and rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn mana(color: usize) -> Mana {
    let mut result = [0; 6];
    result[color] = 1;
    result
}
#[test]
fn the_five_basics_and_five_duals_supply_only_their_printed_colors() {
    for (name, colors) in [
        ("Plains", &[0][..]),
        ("Island", &[1][..]),
        ("Swamp", &[2][..]),
        ("Mountain", &[3][..]),
        ("Forest", &[4][..]),
        ("Haunted Ridge", &[2, 3][..]),
        ("Deserted Beach", &[0, 1][..]),
        ("Overgrown Farmland", &[0, 4][..]),
        ("Rockfall Vale", &[3, 4][..]),
        ("Shipwreck Marsh", &[1, 2][..]),
    ] {
        let p = Player::P1;
        for others in 0..=2 {
            let mut g = scenario(p);
            for _ in 0..others {
                put(&mut g, p, "Forest", Zone::Battlefield);
            }
            put(&mut g, p.other(), "Forest", Zone::Battlefield);
            let land = put(&mut g, p, name, Zone::Hand);
            g.state.players[p.index()].mana = [0; 6];
            act(&mut g, Action::PlayLand { card: land });
            let tapped = g.object_view(land).tapped;
            assert_eq!(
                tapped,
                colors.len() == 2 && others < 2,
                "{name} with {others} other lands"
            );
            if tapped {
                continue;
            }
            if colors.len() == 1 {
                act(&mut g, Action::TapMana { card: land });
                assert_eq!(g.state.players[p.index()].mana, mana(colors[0]));
                continue;
            }
            for color in 0..6 {
                let mut child = g.clone();
                let action = Action::ActivateMana {
                    card: land,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                    production: mana(color),
                };
                if colors.contains(&color) {
                    act(&mut child, action);
                    assert!(child.object_view(land).tapped);
                    assert_eq!(child.state.players[p.index()].mana, mana(color));
                } else {
                    reject(&mut child, action);
                }
            }
        }
    }
}

#[test]
fn evolving_wilds_sacrifices_before_its_private_basic_land_search() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Evolving Wilds", Zone::Battlefield);
    let target = put(&mut g, p, "Swamp", Zone::Library);
    let invalid = put(&mut g, p, "Haunted Ridge", Zone::Library);
    act(
        &mut g,
        Action::Activate {
            card: land,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    pass_pair(&mut g);
    assert!(g.observe(p.other()).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: invalid });
    let mut skip = g.clone();
    act(&mut skip, Action::FinishSearch);
    assert_eq!(skip.object_view(target).zone, Zone::Library);
    act(&mut g, Action::ChooseSearch { card: target });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert!(g.on_battlefield(target) && g.object_view(target).tapped);
}
