use crate::support::*;
use rustmage_core::engine::*;

fn check_cast(game: &mut Game, action: Action, payable: bool) {
    let actor = game.actor().unwrap();
    let view = game.observe(actor);
    assert!(!view.manual_actions);
    let index = view.actions.iter().position(|a| *a == action);
    if !payable {
        reject(game, action.clone());
        assert!(index.is_none(), "listed an unaffordable {action:?}");
        return;
    }

    let before = game.snapshot();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    act(&mut raw, action.clone());
    let index = index.unwrap_or_else(|| panic!("missing payable {action:?}"));
    indexed.apply_index(actor, view.revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.revision(), indexed.revision());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    assert_eq!(indexed.observe(actor).actions, view.actions);
}

fn web_watch(first: Zone, second: Zone) {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let watch = put(
        &mut game,
        p,
        "Interdimensional Web Watch",
        Zone::Battlefield,
    );
    put(&mut game, p, "Vizier of the Menagerie", Zone::Battlefield);
    let a = put(&mut game, p, "Grizzly Bears", first);
    let b = put(&mut game, p, "Grizzly Bears", second);
    let (exiled, top) = if first == Zone::Exile { (a, b) } else { (b, a) };
    game.grant_exile_play_permission(p, game.object_ref(exiled), false);
    choose(&mut game, |a| {
        matches!(a, Action::ActivateMana { card, production, .. }
            if *card == watch && *production == [0, 1, 0, 0, 1, 0])
    });

    check_cast(&mut game, Action::AnnounceExile { card: exiled }, true);
    check_cast(&mut game, Action::AnnounceCast { card: top }, false);
}

#[test]
fn exile_only_mana_does_not_fund_a_library_copy() {
    web_watch(Zone::Exile, Zone::Library);
}

#[test]
fn library_copy_does_not_hide_a_fundable_exile_cast() {
    web_watch(Zone::Library, Zone::Exile);
}

fn angels(linked_first: bool) {
    let p = Player::P0;
    let mut game = scenario(p);
    let ordinary = |game: &mut Game| put(game, p.other(), "Serra Angel", Zone::Exile);
    let first = (!linked_first).then(|| ordinary(&mut game));
    let (linked, _) = threshold_linked_angel(&mut game, p);
    let other = first.unwrap_or_else(|| ordinary(&mut game));
    game.grant_exile_play_permission(p, game.object_ref(other), false);

    check_cast(&mut game, Action::AnnounceExile { card: linked }, true);
    check_cast(&mut game, Action::AnnounceExile { card: other }, false);

    // Both permissions are valid. Only the linked spell can use blue for {W}{W}.
    game.state.players[p.index()].mana = [2, 0, 0, 0, 0, 0];
    for card in [linked, other] {
        check_cast(&mut game, Action::AnnounceExile { card }, true);
    }
}

#[test]
fn linked_angel_does_not_let_another_exiled_copy_spend_blue_mana() {
    angels(true);
}

#[test]
fn ordinary_exile_permission_does_not_hide_the_linked_angel() {
    angels(false);
}
