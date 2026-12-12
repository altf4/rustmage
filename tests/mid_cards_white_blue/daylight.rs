use super::*;
fn change(g: &mut Game, to: DayNight) {
    g.become_day_night(to);
    g.prepare_triggers();
}
fn bottom(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(g, Action::FinishLibrarySelection);
    }
    while g
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::OrderLibraryBottom { .. }))
    {
        choose(g, |a| matches!(a, Action::OrderLibraryBottom { .. }));
    }
}
#[test]
fn sanctifier_and_dawnguard_look_only_on_real_day_changes() {
    let p = Player::P0;
    for name in ["Celestus Sanctifier", "Gavony Dawnguard"] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, source, None);
        settle(&mut g);
        assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
        let outside = put(&mut g, p, "Bear Cub", Zone::Library);
        let large = put(&mut g, p, "Hill Giant", Zone::Library);
        let land = put(&mut g, p, "Island", Zone::Library);
        let top = put(&mut g, p, "Goblin Piker", Zone::Library);
        change(&mut g, DayNight::Night);
        resolve_top(&mut g);
        if name == "Celestus Sanctifier" {
            reject(&mut g, Action::SelectLibrary { card: large });
            act(&mut g, Action::SelectLibrary { card: land });
            if g.legal_actions().contains(&Action::FinishLibrarySelection) {
                act(&mut g, Action::FinishLibrarySelection);
            }
            settle(&mut g);
            assert_eq!(g.object_view(land).zone, Zone::Graveyard);
            assert_eq!(g.state.players[0].library.last(), Some(&top));
        } else {
            reject(&mut g, Action::SelectLibrary { card: large });
            reject(&mut g, Action::SelectLibrary { card: land });
            let mut skip = g.clone();
            act(&mut skip, Action::FinishLibrarySelection);
            bottom(&mut skip);
            settle(&mut skip);
            assert_eq!(skip.object_view(top).zone, Zone::Library);
            act(&mut g, Action::SelectLibrary { card: outside });
            bottom(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(outside).zone, Zone::Hand);
            let shock = put(&mut g, p.other(), "Shock", Zone::Hand);
            act(&mut g, Action::Pass);
            cast(&mut g, shock, Some(Target::Card(source)));
            resolve_top(&mut g);
            act(&mut g, Action::DeclineResolutionMana);
            settle(&mut g);
            assert_eq!(g.object_view(source).damage, 0);
        }
    }
}
#[test]
fn collector_and_sage_observe_both_directions() {
    let p = Player::P1;
    for name in ["Component Collector", "Firmament Sage"] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, source, None);
        settle(&mut g);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
        let gear = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
        let land = put(&mut g, p, "Forest", Zone::Battlefield);
        for (i, designation) in [DayNight::Night, DayNight::Day].into_iter().enumerate() {
            change(&mut g, designation);
            if name == "Firmament Sage" {
                settle(&mut g);
                assert_eq!(g.state.players[1].cards_drawn_this_turn, i as u64 + 1);
            } else {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(land),
                    },
                );
                trigger_target(&mut g, Target::Card(gear));
                resolve_top(&mut g);
                let mut decline = g.clone();
                act(&mut decline, Action::ChooseOptional { accept: false });
                settle(&mut decline);
                assert_eq!(decline.object_view(gear).tapped, i != 0);
                act(&mut g, Action::ChooseOptional { accept: true });
                settle(&mut g);
                assert_eq!(g.object_view(gear).tapped, i == 0);
            }
        }
    }
}
#[test]
fn brutal_cathar_links_each_captive_until_departure_and_watches_ward() {
    let p = Player::P0;
    let mut g = scenario(p);
    let c = put(&mut g, p, "Brutal Cathar", Zone::Hand);
    let a = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut g, c, None);
    resolve_top(&mut g);
    trigger_target(&mut g, Target::Card(a));
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    change(&mut g, DayNight::Night);
    settle(&mut g);
    assert_eq!(g.object_view(c).card.name(), "Moonrage Brute");
    assert!(g.keywords(c).contains(Keywords::FIRST_STRIKE));
    let mut ward = g.clone();
    let shock = put(&mut ward, p.other(), "Shock", Zone::Hand);
    act(&mut ward, Action::Pass);
    cast(&mut ward, shock, Some(Target::Card(c)));
    resolve_top(&mut ward);
    let mut decline = ward.clone();
    act(&mut decline, Action::DeclineResolutionLife);
    settle(&mut decline);
    assert_eq!(decline.object_view(c).damage, 0);
    let life = ward.state.players[1].life;
    act(&mut ward, Action::PayResolutionLife);
    settle(&mut ward);
    assert_eq!(ward.state.players[1].life, life - 3);
    assert_eq!(ward.object_view(c).damage, 2);
    change(&mut g, DayNight::Day);
    trigger_target(&mut g, Target::Card(b));
    settle(&mut g);
    assert_eq!(g.object_view(b).zone, Zone::Exile);
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    g.move_object(c, Zone::Hand);
    for id in [a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    }
}
