use crate::flows::{announce_activation, apply_raw_and_index, choose_targets, resolve};
use crate::{passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

const LUKKA: &str = "Lukka, Coppercoat Outcast";

fn activate(g: &mut Game, source: CardId, ability: u16, targets: &[Target]) {
    announce_activation(g, source, ability);
    choose_targets(g, targets);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn lukka_grants_a_paid_creature_cast_permission_that_tracks_any_matching_walker() {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = play(&mut g, LUKKA, None);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
    assert!(g.object_view(walker).has_subtype("Lukka"));
    reject(&mut g, activation(walker, 2));
    let deeper = put(&mut g, p, "Gloom Pangolin", Zone::Library);
    let creature = put(&mut g, p, "Frenzied Raptor", Zone::Library);
    let land = put(&mut g, p, "Island", Zone::Library);
    let instant = put(&mut g, p, "Shock", Zone::Library);
    activate(&mut g, walker, 0, &[]);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 6);
    settle(&mut g);
    reject(&mut g, activation(walker, 0));
    assert_eq!(g.top_library_card(p), Some(deeper));
    for id in [creature, land, instant] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    let grants = g.observe(p).exile_permissions;
    assert_eq!(grants.len(), 1);
    assert!(grants[0].cast_only);
    assert_eq!(grants[0].object, g.object_ref(creature));
    assert_eq!(grants[0].expiry, ExilePlayExpiry::WhileExiled);
    reject(&mut g, Action::PlayLand { card: land });
    reject(&mut g, Action::AnnounceExile { card: instant });
    let action = Action::AnnounceExile { card: creature };
    assert!(g.legal_actions().contains(&action));
    g.move_object(walker, Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Lukka, Bound to Ruin", Zone::Battlefield);
    g.add_counter(foreign, CounterKind::Loyalty, 4);
    reject(&mut g, action.clone());
    let next = put(&mut g, p, "Lukka, Bound to Ruin", Zone::Battlefield);
    g.add_counter(next, CounterKind::Loyalty, 4);
    let mut stale = g.clone();
    stale.move_object(creature, Zone::Graveyard);
    stale.move_object(creature, Zone::Exile);
    reject(&mut stale, action.clone());
    g.state.players[1].mana = [0; 6];
    reject(&mut g, action.clone());
    g.state.players[1].mana = [0, 0, 0, 1, 0, 2];
    apply_raw_and_index(&mut g, action);
    pay(&mut g);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
}

#[test]
fn lukka_trades_up_strictly_and_bottoms_the_publicly_revealed_remainder_even_on_a_miss() {
    let p = Player::P0;
    for hit in [false, true] {
        let mut g = scenario(p);
        let walker = play(&mut g, LUKKA, None);
        let target = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Frenzied Raptor", Zone::Battlefield);
        let deeper = put(&mut g, p, "Mountain", Zone::Library);
        let selected = hit.then(|| put(&mut g, p, "Gloom Pangolin", Zone::Library));
        let spell = put(&mut g, p, "Clash of Titans", Zone::Library);
        let equal = put(&mut g, p, "Durable Coilbug", Zone::Library);
        let before = g.state.players[0].library.len();
        let rng = g.state.rng;
        announce_activation(&mut g, walker, 1);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        choose_targets(&mut g, &[Target::Card(target)]);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 3);
        let mut stale = g.clone();
        stale.move_object(target, Zone::Exile);
        stale.move_object(target, Zone::Battlefield);
        resolve(&mut stale);
        assert_eq!(stale.top_library_card(p), Some(equal));
        assert_eq!(stale.state.rng, rng);
        passes(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Exile);
        for viewer in [p, p.other()] {
            assert_eq!(
                g.observe(viewer).library_selection.unwrap().remaining.len(),
                if hit { 3 } else { before }
            );
        }
        for invalid in [equal, spell] {
            reject(&mut g, Action::SelectLibrary { card: invalid });
        }
        if let Some(card) = selected {
            reject(&mut g, Action::FinishLibrarySelection);
            act(&mut g, Action::SelectLibrary { card });
        }
        apply_raw_and_index(&mut g, Action::FinishLibrarySelection);
        settle(&mut g);
        assert_ne!(g.state.rng, rng);
        assert_eq!(g.state.players[0].library.len(), before - usize::from(hit));
        if let Some(card) = selected {
            assert_eq!(g.object_view(card).zone, Zone::Battlefield);
            assert_eq!(g.top_library_card(p), Some(deeper));
            let bottom = &g.state.players[0].library[..2];
            assert!(bottom.contains(&equal) && bottom.contains(&spell));
        }
    }
}

#[test]
fn lukka_samples_the_merged_top_cards_mana_value_before_exiling_all_components() {
    let p = Player::P0;
    let mut g = scenario(p);
    let walker = play(&mut g, LUKKA, None);
    let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let component = put(&mut g, p, "Porcuparrot", Zone::Hand);
    let cost = ManaCost {
        generic: 2,
        colored: [0, 0, 0, 1, 0, 0],
    };
    act(
        &mut g,
        Action::AnnounceMutate {
            card: component,
            face: CastFace::Normal,
            cost,
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        },
    );
    choose_targets(&mut g, &[Target::Card(host)]);
    pay(&mut g);
    passes(&mut g);
    act(&mut g, Action::ChooseMutationPlacement { on_top: true });
    settle(&mut g);
    let selected = put(&mut g, p, "Lava Serpent", Zone::Library);
    let too_small = put(&mut g, p, "Frenzied Raptor", Zone::Library);
    let equal = put(&mut g, p, "Porcuparrot", Zone::Library);
    activate(&mut g, walker, 1, &[Target::Card(host)]);
    passes(&mut g);
    let order = g.observe(p).merge_ordering_choice.unwrap();
    assert_eq!(order.destination, Zone::Exile);
    assert_eq!(order.components.len(), 2);
    assert!(g.observe(p.other()).merge_ordering_choice.is_none());
    for first in order.components {
        let mut branch = g.clone();
        apply_raw_and_index(&mut branch, Action::ChooseMergeOrder { first });
        for id in [host, component] {
            assert_eq!(branch.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(
            branch.observe(p).library_selection.unwrap().remaining.len(),
            3
        );
        for card in [equal, too_small] {
            reject(&mut branch, Action::SelectLibrary { card });
        }
        act(&mut branch, Action::SelectLibrary { card: selected });
        act(&mut branch, Action::FinishLibrarySelection);
        settle(&mut branch);
        assert_eq!(branch.object_view(selected).zone, Zone::Battlefield);
    }
}

#[test]
fn lukka_ultimate_uses_each_friendly_dealers_current_power_and_ignores_player_hexproof() {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = play(&mut g, LUKKA, None);
    g.add_counter(walker, CounterKind::Loyalty, 2);
    let lifelink = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(lifelink, CounterKind::Lifelink, 1);
    let other = put(&mut g, p, "Frenzied Raptor", Zone::Battlefield);
    put(&mut g, p.other(), "Lava Serpent", Zone::Battlefield);
    activate(&mut g, walker, 2, &[]);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    g.add_counter(lifelink, CounterKind::PlusOne, 1);
    let mut stale = g.clone();
    stale.move_object(other, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(
        (stale.state.players[0].life, stale.state.players[1].life),
        (17, 23)
    );
    act(&mut g, Action::Pass);
    play(&mut g, "Surge of Salvation", None);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (13, 23));
}
