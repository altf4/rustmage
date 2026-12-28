//! Snow activation costs and alternative upkeep payments.
use super::permanents::{activate, play, pool};
use crate::flows::{apply_raw_and_index, checkpoint, start_step};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn erosion_offers_the_land_controller_one_mana_or_one_life_on_their_upkeep() {
    let mut g = scenario(P);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    let aura = play(&mut g, "Erosion", Some(Target::Card(land)));
    start_step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    g.state.active = Q;
    start_step(&mut g, Step::Upkeep);
    g.state.players[1].mana = pool("C");
    checkpoint(&mut g, Action::DeclineResolutionMana);
    assert_eq!(g.actor(), Some(Q));
    for index in [0, 1] {
        let mut branch = g.clone();
        apply_raw_and_index(&mut branch, Action::ChooseResolutionCost { index });
        act(
            &mut branch,
            Action::PayResolutionMana {
                payment: if index == 0 { pool("C") } else { [0; 6] },
            },
        );
        settle(&mut branch);
        assert!(branch.on_battlefield(land) && branch.on_battlefield(aura));
        assert_eq!(
            branch.state.players[1].mana,
            if index == 0 { [0; 6] } else { pool("C") }
        );
        assert_eq!(
            branch.state.players[1].life,
            if index == 0 { 20 } else { 19 }
        );
        assert_eq!(branch.state.players[0].life, 20);
    }
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}
#[test]
fn gelid_shackles_restricts_the_bearer_and_spends_snow_for_temporary_defender() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Manakin", Zone::Battlefield);
    let can_tap = |g: &Game| {
        g.legal_actions().iter().any(|a|matches!(a,Action::ActivateMana{card,..}|Action::AnnounceMana{card,..} if *card==unit))
    };
    assert!(can_tap(&g));
    let card = play(&mut g, "Gelid Shackles", Some(Target::Card(unit)));
    assert!(g.object_view(card).snow);
    assert!(!can_tap(&g));
    assert!(g.combat_restricted(unit, false));
    assert!(!g.combat_restricted(unit, true));
    reject(
        &mut g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    g.state.players[0].mana = [0; 6];
    let snow = put(&mut g, P, "Snow-Covered Forest", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: snow });
    activate(&mut g, card, 0, None);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.keywords(unit).contains(Keywords::DEFENDER));
    g.move_object(card, Zone::Exile);
    assert!(can_tap(&g));
    assert!(!g.combat_restricted(unit, false));
    assert!(g.keywords(unit).contains(Keywords::DEFENDER));
    g.finish_cleanup();
    assert!(!g.keywords(unit).contains(Keywords::DEFENDER));
}
