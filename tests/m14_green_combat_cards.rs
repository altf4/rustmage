use crate::{
    activation,
    flows::{advance, attack, start_step},
    forks::{aim, branch},
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn bramblecrush_rechecks_noncreature_status_after_mutavault_animates() {
    let mut g = scenario(P);
    let vault = put(&mut g, Q, "Mutavault", Battlefield);
    let creature = put(&mut g, Q, "Sliver Construct", Battlefield);
    let own = put(&mut g, P, "Forest", Battlefield);
    let spell = put(&mut g, P, "Bramblecrush", Hand);
    branch(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target_card(creature));
    let mut friendly = g.clone();
    aim(&mut friendly, Target::Card(own));
    pay(&mut friendly);
    settle(&mut friendly);
    assert_eq!(friendly.object_view(own).zone, Graveyard);
    aim(&mut g, Target::Card(vault));
    pay(&mut g);
    let mut destroyed = g.clone();
    settle(&mut destroyed);
    assert_eq!(destroyed.object_view(vault).zone, Graveyard);
    act(&mut g, Action::Pass);
    branch(&mut g, activation(vault, 1));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(vault).zone, Battlefield);
    assert_eq!(stats(&g, vault), (2, 2));
    assert_eq!(g.object_view(spell).zone, Graveyard);
}

#[test]
fn flashing_the_alpha_can_pump_itself_or_an_enemy_for_one_turn() {
    let mut g = scenario(Q);
    let alpha = put(&mut g, P, "Briarpack Alpha", Hand);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    let land = put(&mut g, P, "Forest", Battlefield);
    act(&mut g, Action::Pass);
    cast(&mut g, alpha, None);
    passes(&mut g);
    reject(&mut g, target_card(land));
    reject(&mut g, Action::FinishTargets);
    for (id, base) in [(alpha, 3), (enemy, 2)] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        if id == enemy {
            child.move_object(alpha, Exile);
        }
        settle(&mut child);
        assert_eq!(stats(&child, id), (base + 2, base + 2));
        child.finish_cleanup();
        assert_eq!(stats(&child, id), (base, base));
    }
}

#[test]
fn enlarge_requires_one_legal_block_and_allows_additional_blockers() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let [first, second] = [(); 2].map(|_| put(&mut g, Q, "Hill Giant", Battlefield));
    let spell = put(&mut g, P, "Enlarge", Hand);
    cast(&mut g, spell, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (9, 9));
    assert!(g.keywords(bear).contains(Keywords::TRAMPLE));
    attack(&mut g, bear);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(&mut g, Action::FinishBlockers);
    let block = |blocker| Action::Block {
        attacker: bear,
        blocker,
    };
    branch(&mut g, block(first));
    assert!(g.legal_actions().contains(&block(second)));
    branch(&mut g, Action::FinishBlockers);
    g.finish_cleanup();
    assert_eq!(stats(&g, bear), (2, 2));
    assert!(!g.keywords(bear).contains(Keywords::TRAMPLE));
}

#[test]
fn double_green_tusker_is_a_beast_for_advocate() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Kalonian Tusker", Hand);
    put(&mut g, P, "Advocate of the Beast", Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    reject(&mut g, Action::AnnounceCast { card });
    g.state.players[0].mana = [0, 0, 0, 0, 2, 0];
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&g, card), (3, 3));
    assert!(g.object_view(card).has_subtype("Beast"));
    start_step(&mut g, Step::End);
    branch(&mut g, target_card(card));
    settle(&mut g);
    assert_eq!(stats(&g, card), (4, 4));
}

#[test]
fn trollhide_grants_the_bearer_a_regeneration_shield_that_outlasts_the_aura() {
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Hill Giant", Battlefield);
    let aura = put(&mut g, P, "Trollhide", Hand);
    cast(&mut g, aura, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(stats(&g, body), (5, 5));
    let shield = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    reject(&mut g, shield.clone());
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, shield.clone());
    g.state.players[1].mana = [0, 0, 0, 0, 1, 1];
    branch(&mut g, shield);
    pay(&mut g);
    g.move_object(aura, Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, body), (3, 3));
    assert_eq!(g.state.players[1].mana, [0; 6]);
    let object = g.object_ref(body);
    let bolt = put(&mut g, P, "Lightning Strike", Hand);
    cast(&mut g, bolt, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(g.object_ref(body), object);
    assert!(g.object_view(body).tapped);
    assert_eq!(g.object_view(body).damage, 0);
    let murder = put(&mut g, P, "Murder", Hand);
    cast(&mut g, murder, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Graveyard);
}

#[test]
fn witchstalker_checks_opposing_cast_color_and_turn_once_before_resolution() {
    for (active, name, triggers) in [
        (P, "Agony Warp", true),
        (P, "Think Twice", true),
        (P, "Murder", true),
        (P, "Shock", false),
        (Q, "Think Twice", false),
    ] {
        let mut g = scenario(active);
        let wolf = put(&mut g, P, "Witchstalker", Battlefield);
        let body = put(&mut g, P, "Aegis Turtle", Battlefield);
        let spell = put(&mut g, Q, name, Hand);
        assert!(g.keywords(wolf).contains(Keywords::HEXPROOF));
        if active == P {
            act(&mut g, Action::Pass);
        }
        branch(&mut g, Action::AnnounceCast { card: spell });
        if name != "Think Twice" {
            reject(&mut g, target_card(wolf));
            if name == "Agony Warp" {
                act(&mut g, target_card(body));
            }
            aim(&mut g, Target::Card(body));
        }
        pay(&mut g);
        assert_eq!(g.state.stack.len(), 1 + usize::from(triggers));
        if triggers {
            passes(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Stack);
        }
        assert_eq!(
            g.counter_count(wolf, CounterKind::PlusOne),
            u64::from(triggers)
        );
        settle(&mut g);
    }
}
