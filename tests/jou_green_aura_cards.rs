//! Mana-producing lands and the two casting paths of Spirespine.
use crate::{jou_green_cards::*, support::*};
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

#[test]
fn market_festival_gives_both_color_choices_to_the_enchanted_land_controller() {
    let mut g = scenario(P);
    let aura = put(&mut g, P, "Market Festival", Zone::Hand);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let creature = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, target(creature));
    act(&mut g, target(land));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(land)));
    let before = g.state.players[0].mana;
    g.state.players[1].mana = [0; 6];
    act(&mut g, Action::Pass);
    fork(&mut g, Action::TapMana { card: land });
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.observe(Q).mana_tap_bonus_source, Some(g.object_ref(aura)));
    assert!(g.state.stack.is_empty());
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_eq!(
        g.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::ChooseMana { .. }))
            .count(),
        15
    );
    for mut production in [[0, 1, 1, 0, 0, 0], [0, 0, 0, 2, 0, 0]] {
        let mut branch = g.clone();
        fork(&mut branch, Action::ChooseMana { production });
        production[4] += 1;
        assert_eq!(branch.state.players[1].mana, production);
        assert_eq!(branch.state.players[0].mana, before);
        assert_eq!(branch.state.pending, Pending::Priority);
    }
}

#[test]
fn flashed_dictate_applies_to_both_players_lands_and_not_creature_mana() {
    let mut g = scenario(P);
    let dictate = put(&mut g, Q, "Dictate of Karametra", Zone::Hand);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let other = put(&mut g, Q, "Island", Zone::Battlefield);
    let elf = put(&mut g, P, "Llanowar Elves", Zone::Battlefield);
    act(&mut g, Action::Pass);
    cast(&mut g, dictate, None);
    settle(&mut g);
    for player in &mut g.state.players {
        player.mana = [0; 6];
    }
    act(&mut g, Action::TapMana { card: land });
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 2, 0]);
    choose(
        &mut g,
        |a| matches!(a,Action::TapMana{card}|Action::ActivateMana{card,..} if *card==elf),
    );
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 3, 0]);
    act(&mut g, Action::Pass);
    act(&mut g, Action::TapMana { card: other });
    assert_eq!(g.state.players[1].mana, [0, 2, 0, 0, 0, 0]);
    assert!(g.state.stack.is_empty());
}

fn must_block(g: &mut Game, blocker: CardId) {
    let active = g.state.active;
    let attacker = put(g, active, "Bear Cub", Zone::Battlefield);
    attack(g, &[attacker]);
    let mut unable = g.clone();
    unable.state.objects[blocker as usize].tapped = true;
    act(&mut unable, Action::FinishBlockers);
    reject(g, Action::FinishBlockers);
    act(g, Action::Block { blocker, attacker });
    act(g, Action::FinishBlockers);
    assert_eq!(g.state.blocks, [(blocker, attacker)]);
}

#[test]
fn spirespine_must_block_as_a_creature_and_obliges_its_bearer_while_bestowed() {
    let mut g = scenario(P);
    let spine = put(&mut g, P, "Spirespine", Zone::Hand);
    let bestow = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(spine),
        face: CastFace::Bestow,
        cost: ManaCost::with_symbols(4, &[ChoiceColor::Green]),
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    };
    reject(&mut g, bestow.clone());
    let mut normal = g.clone();
    cast(&mut normal, spine, None);
    settle(&mut normal);
    assert_eq!(stats(&normal, spine), (4, 1));
    end_turn(&mut normal);
    must_block(&mut normal, spine);
    let host = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 3];
    reject(&mut g, bestow.clone());
    g.state.players[0].mana[5] += 1;
    fork(&mut g, bestow);
    act(&mut g, target(host));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(spine).has_subtype("Aura"));
    assert!(!g.object_view(spine).is_creature());
    let mut stale = g.clone();
    stale.move_object(host, Zone::Exile);
    stale.move_object(host, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.is_creature(spine));
    assert_eq!(stats(&stale, spine), (4, 1));
    assert_eq!(stats(&stale, host), (2, 2));
    settle(&mut g);
    let exact = g.object_ref(spine);
    assert_eq!(g.object_view(spine).attached_to, Some(g.object_ref(host)));
    assert!(!g.is_creature(spine));
    assert_eq!(stats(&g, host), (6, 3));
    must_block(&mut g.clone(), host);
    g.move_object(host, Zone::Graveyard);
    g.state_based_actions();
    assert_eq!(g.object_ref(spine), exact);
    assert_eq!(g.object_view(spine).controller, P);
    assert!(!g.object_view(spine).has_subtype("Aura"));
    assert_eq!(stats(&g, spine), (4, 1));
    end_turn(&mut g);
    must_block(&mut g, spine);
}
