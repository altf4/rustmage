use crate::support::*;
use rustmage_core::engine::*;

#[test]
fn peel_returns_both_creatures_before_the_wardens_prisoner_enters() {
    let p = Player::P0;
    let other = p.other();
    let mut game = scenario(p);
    let prisoner = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    let jailer = put(&mut game, p, "Fairgrounds Warden", Zone::Hand);
    cast(&mut game, jailer, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(prisoner),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(prisoner).zone, Zone::Exile);
    let watcher = put(&mut game, other, "Soul Warden", Zone::Battlefield);
    let spell = put(&mut game, p, "Peel from Reality", Zone::Hand);
    let before = game.state.players[other.index()].life;
    announce(
        &mut game,
        spell,
        &[Target::Card(jailer), Target::Card(watcher)],
    );
    let mut partial = game.clone();
    partial.change_controller(partial.object_ref(watcher), p);
    settle(&mut partial);
    assert!(partial.on_battlefield(watcher) && partial.on_battlefield(prisoner));
    assert_eq!(partial.state.players[p.index()].life, 21);
    settle(&mut game);
    assert!(game.on_battlefield(prisoner));
    for id in [jailer, watcher] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(game.state.players[other.index()].life, before);
}
