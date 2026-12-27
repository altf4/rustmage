//! Alternative prices on artifacts and Auras use the same printed payment clauses.
use super::permanents::{play, pool, produce};
use crate::flows::{apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn alternative(g: &Game, id: CardId, generic: u32) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(id),
        face: CastFace::Normal,
        cost: ManaCost {
            colored: [0; 6],
            generic,
        },
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

fn pay_alternative(g: &mut Game, material: CardId, wrong: CardId, land: bool) {
    let mut checked = false;
    for _ in 0..16 {
        if g.state.announcing.is_none() {
            break;
        }
        let object = g.object_ref(material);
        let pick = Action::ChooseAdditionalCost { object };
        let tap = Action::TapMana { card: material };
        if g.legal_actions().contains(&pick) {
            let bad = g.object_ref(wrong);
            reject(g, Action::ChooseAdditionalCost { object: bad });
            apply_raw_and_index(g, pick);
            checked = true;
        } else if land && g.legal_actions().contains(&tap) {
            act(g, tap);
        } else {
            choose(g, |a| {
                matches!(
                    a,
                    Action::BeginOrderedCosts
                        | Action::ChooseCastCost { .. }
                        | Action::FinishAdditionalCostGroup
                        | Action::PayCosts { .. }
                )
            });
        }
    }
    assert!(checked && g.state.announcing.is_none());
}
#[test]
fn borderposts_can_tap_the_returned_basic_for_their_alternative_price() {
    for (name, colors) in [
        ("Veinfire Borderpost", ["B", "R"]),
        ("Fieldmist Borderpost", ["W", "U"]),
        ("Firewild Borderpost", ["R", "G"]),
        ("Mistvein Borderpost", ["U", "B"]),
        ("Wildfield Borderpost", ["G", "W"]),
    ] {
        let mut g = scenario(P);
        let nonbasic = put(&mut g, P, "Evolving Wilds", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let action = alternative(&g, card, 1);
        let basic = put(&mut g, Q, "Island", Zone::Battlefield);
        reject(&mut g, action.clone());
        let island = g.object_ref(basic);
        g.change_controller(island, P);
        let mut normal = g.clone();
        cast(&mut normal, card, None);
        settle(&mut normal);
        assert!(normal.object_view(card).tapped);
        assert!(normal.on_battlefield(basic));
        g.state.players[0].mana = [0; 6];
        apply_raw_and_index(&mut g, action);
        pay_alternative(&mut g, basic, nonbasic, true);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.object_view(basic).zone, Zone::Hand);
        assert_eq!(g.object_view(basic).owner, Q);
        assert!(g.on_battlefield(nonbasic));
        settle(&mut g);
        assert!(g.on_battlefield(card) && g.object_view(card).tapped);
        g.untap_active_player();
        for color in colors {
            let mut route = g.clone();
            produce(&mut route, card, pool(color));
            assert_eq!(route.state.players[0].mana, pool(color));
            assert!(route.object_view(card).tapped);
        }
    }
}
#[test]
fn lashknife_requires_a_plains_and_an_untapped_creature_on_its_alternative_route() {
    let mut g = scenario(P);
    let friend = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let opponent = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let mut ordinary = g.clone();
    play(&mut ordinary, "Lashknife", Some(Target::Card(friend)));
    assert!(!ordinary.object_view(friend).tapped);
    assert!(ordinary.keywords(friend).contains(Keywords::FIRST_STRIKE));
    let card = put(&mut g, P, "Lashknife", Zone::Hand);
    let action = alternative(&g, card, 0);
    g.state.players[0].mana = [0; 6];
    put(&mut g, Q, "Plains", Zone::Battlefield);
    reject(&mut g, action.clone());
    let plains = put(&mut g, P, "Plains", Zone::Battlefield);
    g.state.objects[plains as usize].tapped = true;
    g.state.objects[friend as usize].tapped = true;
    reject(&mut g, action.clone());
    g.state.objects[friend as usize].tapped = false;
    act(&mut g, action);
    choose_targets(&mut g, &[Target::Card(opponent)]);
    pay_alternative(&mut g, friend, opponent, false);
    assert!(g.object_view(friend).tapped);
    settle(&mut g);
    assert!(g.keywords(opponent).contains(Keywords::FIRST_STRIKE));
    assert_eq!(
        g.object_view(card).attached_to,
        Some(g.object_ref(opponent))
    );
}
