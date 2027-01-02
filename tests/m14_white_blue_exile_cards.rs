//! Entry copies and creature exile that lasts only while the original source remains.
use crate::{
    flows::advance,
    forks::{aim, branch},
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn copy(object: ObjectRef) -> Action {
    Action::ChooseEntryCopy {
        object: Some(object),
    }
}

#[test]
fn priest_exiles_only_an_opposing_creature_and_returns_a_new_object_to_its_owner() {
    let mut g = scenario(P);
    let captive = put(&mut g, P, "Bear Cub", Battlefield);
    g.change_controller(g.object_ref(captive), Q);
    let before = g.object_ref(captive);
    g.add_counter(captive, CounterKind::PlusOne, 1);
    let axe = put(&mut g, Q, "Bonesplitter", Battlefield);
    assert!(g.attach_equipment(g.object_ref(axe), before));
    let aura = put(&mut g, P, "Pacifism", Hand);
    cast(&mut g, aura, Some(Target::Card(captive)));
    settle(&mut g);
    let priest = put(&mut g, P, "Banisher Priest", Hand);
    cast(&mut g, priest, None);
    passes(&mut g);
    assert_eq!(stats(&g, priest), (2, 2));
    for id in [priest, axe, aura] {
        reject(&mut g, target_card(id));
    }
    reject(&mut g, Action::FinishTargets);
    branch(&mut g, target_card(captive));
    let mut early = g.clone();
    let burn = put(&mut early, P, "Shock", Hand);
    cast(&mut early, burn, Some(Target::Card(priest)));
    settle(&mut early);
    assert_eq!(early.object_ref(captive), before);
    assert_eq!(early.object_view(captive).controller, Q);
    assert_eq!(early.object_view(aura).attached_to, Some(before));
    let mut friendly = g.clone();
    friendly.change_controller(before, P);
    settle(&mut friendly);
    assert!(friendly.on_battlefield(captive));
    settle(&mut g);
    assert_eq!(g.object_view(captive).zone, Exile);
    assert_eq!(g.object_view(aura).zone, Graveyard);
    assert!(g.on_battlefield(axe) && g.object_view(axe).attached_to.is_none());
    g.change_controller(g.object_ref(priest), Q);
    assert_eq!(g.object_view(captive).zone, Exile);
    let bounce = put(&mut g, P, "Disperse", Hand);
    cast(&mut g, bounce, Some(Target::Card(priest)));
    passes(&mut g);
    assert!(g.state.stack.is_empty() && g.on_battlefield(captive));
    assert_ne!(g.object_ref(captive), before);
    assert_eq!(g.object_view(captive).controller, P);
    assert_eq!(stats(&g, captive), (2, 2));
    assert_eq!(g.counter_count(captive, CounterKind::PlusOne), 0);
}

#[test]
fn clone_copies_only_copiable_values_and_can_decline_or_copy_a_token_or_copy() {
    let mut g = scenario(P);
    let scout = put(&mut g, Q, "Gladecover Scout", Battlefield);
    g.state.objects[scout as usize].tapped = true;
    g.add_counter(scout, CounterKind::PlusOne, 3);
    let charge = put(&mut g, P, "Zephyr Charge", Battlefield);
    let visionary = put(&mut g, Q, "Elvish Visionary", Battlefield);
    let ballista = put(&mut g, P, "Walking Ballista", Battlefield);
    g.add_counter(ballista, CounterKind::PlusOne, 3);
    g.create_tokens(Q, Card::from_catalogue_id(5332), 1, false);
    let token = g.controlled_token_ids(Q).next().unwrap();
    let clone = put(&mut g, P, "Clone", Hand);
    cast(&mut g, clone, None);
    passes(&mut g);
    let forbidden = copy(g.object_ref(charge));
    reject(&mut g, forbidden);
    for object in [None, Some(g.object_ref(ballista))] {
        let mut zero = g.clone();
        branch(&mut zero, Action::ChooseEntryCopy { object });
        settle(&mut zero);
        assert_eq!(zero.object_view(clone).zone, Graveyard);
        assert!(zero.on_battlefield(ballista));
    }
    let mut cat = g.clone();
    branch(&mut cat, copy(g.object_ref(token)));
    settle(&mut cat);
    assert!(cat.has_subtype(clone, "Cat") && !cat.object_view(clone).is_token());
    assert_eq!(stats(&cat, clone), (2, 2));
    assert_eq!(cat.object_view(clone).colors, colors::WHITE);
    let mut draw = g.clone();
    branch(&mut draw, copy(g.object_ref(visionary)));
    settle(&mut draw);
    assert_eq!(draw.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(draw.state.players[1].cards_drawn_this_turn, 0);
    let chosen = copy(g.object_ref(scout));
    branch(&mut g, chosen);
    settle(&mut g);
    let second = put(&mut g, P, "Clone", Hand);
    cast(&mut g, second, None);
    passes(&mut g);
    let already_copying = copy(g.object_ref(clone));
    branch(&mut g, already_copying);
    settle(&mut g);
    for card in [clone, second] {
        assert_eq!(g.object_view(card).name, "Gladecover Scout");
        assert!(g.keywords(card).contains(Keywords::HEXPROOF));
        assert!(!g.object_view(card).tapped);
        assert_eq!(stats(&g, card), (1, 1));
    }
}

#[test]
fn whale_exiles_before_blocks_and_a_returning_clone_cannot_copy_the_departed_whale() {
    let mut g = scenario(P);
    let whale = put(&mut g, P, "Colossal Whale", Battlefield);
    let guard = put(&mut g, Q, "Bear Cub", Battlefield);
    let island = put(&mut g, Q, "Hallowed Fountain", Battlefield);
    let walker = put(&mut g, Q, "Jace, Memory Adept", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let clone = put(&mut g, P, "Clone", Hand);
    cast(&mut g, clone, None);
    passes(&mut g);
    let bear = copy(g.object_ref(guard));
    branch(&mut g, bear);
    settle(&mut g);
    g.change_controller(g.object_ref(clone), Q);
    let original = g.object_ref(whale);
    assert_eq!(stats(&g, whale), (5, 5));
    let defender = g.object_ref(walker);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(
        &mut g,
        Action::AttackPlaneswalker {
            card: whale,
            defender,
        },
    );
    act(&mut g, Action::FinishAttackers);
    reject(&mut g, target_card(whale));
    reject(&mut g, target_card(walker));
    aim(&mut g, Target::Card(clone));
    let mut early = g.clone();
    early.move_object(whale, Graveyard);
    passes(&mut early);
    let accept = Action::ChooseOptional { accept: true };
    if early.legal_actions().contains(&accept) {
        act(&mut early, accept.clone());
    }
    settle(&mut early);
    assert!(early.on_battlefield(clone));
    passes(&mut g);
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert!(decline.on_battlefield(clone));
    branch(&mut g, accept);
    assert_eq!(g.object_view(clone).zone, Exile);
    let mut blocked = g.clone();
    advance(&mut blocked, |g| g.state.pending == Pending::Blockers);
    let block = Action::Block {
        attacker: whale,
        blocker: guard,
    };
    reject(&mut blocked, block.clone());
    blocked.move_object(island, Graveyard);
    branch(&mut blocked, block);
    let bounce = put(&mut g, P, "Disperse", Hand);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut g, bounce, Some(Target::Card(whale)));
    passes(&mut g);
    assert_eq!(g.object_view(whale).zone, Hand);
    assert_eq!(g.actor(), Some(P));
    reject(&mut g, copy(original));
    let choose = copy(g.object_ref(guard));
    branch(&mut g, choose);
    settle(&mut g);
    assert_eq!(g.object_view(clone).name, "Bear Cub");
    assert_eq!(g.object_view(clone).controller, P);
}

#[test]
fn tidebinder_taps_even_if_control_lapses_but_only_a_continuous_link_locks_the_target() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Bear Cub", Battlefield);
    let white = put(&mut g, Q, "Suntail Hawk", Battlefield);
    let red = put(&mut g, Q, "Hill Giant", Battlefield);
    let green = put(&mut g, Q, "Bear Cub", Battlefield);
    let multi = put(&mut g, Q, "Swiftblade Vindicator", Battlefield);
    g.state.objects[multi as usize].tapped = true;
    let mage = put(&mut g, P, "Tidebinder Mage", Hand);
    cast(&mut g, mage, None);
    passes(&mut g);
    assert_eq!(stats(&g, mage), (2, 2));
    for id in [own, mage, white] {
        reject(&mut g, target_card(id));
    }
    for id in [red, green, multi] {
        let mut child = g.clone();
        branch(&mut child, target_card(id));
        let provider = child.object_ref(mage);
        let mut early = child.clone();
        early.change_controller(provider, Q);
        early.change_controller(provider, P);
        settle(&mut early);
        assert!(early.object_view(id).tapped);
        early.state.active = Q;
        early.untap_active_player();
        assert!(!early.object_view(id).tapped);
        let mut illegal = child.clone();
        illegal.set_color_effects(&[id], colors::WHITE, AnimationDuration::Permanent);
        settle(&mut illegal);
        illegal.state.active = Q;
        illegal.untap_active_player();
        assert!(!illegal.object_view(id).tapped);
        settle(&mut child);
        assert!(child.object_view(id).tapped);
        child.set_color_effects(&[id], colors::WHITE, AnimationDuration::Permanent);
        child.state.active = Q;
        child.untap_active_player();
        assert!(child.object_view(id).tapped);
        child.change_controller(child.object_ref(id), P);
        child.state.active = P;
        child.untap_active_player();
        assert!(child.object_view(id).tapped);
        child.change_controller(provider, Q);
        child.change_controller(provider, P);
        child.untap_active_player();
        assert!(!child.object_view(id).tapped);
    }
}
