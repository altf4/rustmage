use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn activate(g: &mut Game, id: CardId, n: u16, target: Option<Target>) {
    act(
        g,
        Action::AnnounceActivate {
            card: id,
            ability: n,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(g, Action::ChooseTarget { target });
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn cast_mode(g: &mut Game, p: Player, name: &str, mode: u16) {
    let id = put(g, p, name, Zone::Hand);
    act(g, Action::AnnounceCast { card: id });
    act(g, Action::ChooseMode { mode });
    pay(g);
    resolve(g);
}

fn scry_to_top(g: &mut Game, count: usize) {
    assert!(
        g.observe(g.actor().unwrap().other())
            .library_choice
            .is_none()
    );
    for _ in 0..count {
        choose(g, |a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
}

const PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

#[test]
fn kaylas_command_resolves_each_of_the_six_mode_pairs_in_printed_order() {
    let p = Player::P0;
    for (mode, (first, second)) in PAIRS.into_iter().enumerate() {
        let mut g = scenario(p);
        let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let plains = put(&mut g, p, "Plains", Zone::Library);
        cast_mode(&mut g, p, "Kayla's Command", mode as u16);
        let has = |n| first == n || second == n;
        let construct = g.controlled_token_ids(p).next();
        assert_eq!(construct.is_some(), has(0));
        if let Some(id) = construct {
            assert!(g.has_subtype(id, "Construct"));
            assert_eq!(stats(&g, id), (2, 2));
        }
        let chosen = construct.unwrap_or(own);
        if has(1) {
            let bad = Action::ChooseEffectObject {
                object: g.object_ref(foe),
            };
            reject(&mut g, bad);
            let object = g.object_ref(chosen);
            act(&mut g, Action::ChooseEffectObject { object });
            assert_eq!(g.counter_count(chosen, CounterKind::PlusOne), 1);
            assert!(g.keywords(chosen).contains(Keywords::DOUBLE_STRIKE));
        }
        if has(2) {
            act(&mut g, Action::ChooseSearch { card: plains });
            if g.legal_actions().contains(&Action::FinishSearch) {
                act(&mut g, Action::FinishSearch);
            }
            assert_eq!(g.object_view(plains).zone, Zone::Hand);
        }
        if has(3) {
            scry_to_top(&mut g, 2);
        }
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].life,
            if has(3) { 22 } else { 20 }
        );
    }
}
#[test]
fn urzas_command_resolves_each_mode_pair_and_the_construct_counts_both_tokens() {
    let p = Player::P1;
    for (mode, (first, second)) in PAIRS.into_iter().enumerate() {
        let mut g = scenario(p);
        let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        cast_mode(&mut g, p, "Urza's Command", mode as u16);
        let has = |n| first == n || second == n;
        if has(3) {
            scry_to_top(&mut g, 1);
        }
        settle(&mut g);
        assert_eq!(g.hand_count(p), usize::from(has(3)));
        assert_eq!(stats(&g, own), (2, 2));
        assert_eq!(stats(&g, foe), (if has(0) { 0 } else { 2 }, 2));
        let tokens: Vec<_> = g.controlled_token_ids(p).collect();
        assert_eq!(tokens.len(), usize::from(has(1)) + usize::from(has(2)));
        assert_eq!(
            tokens.iter().any(|&t| g.has_subtype(t, "Powerstone")),
            has(1)
        );
        for &t in &tokens {
            assert!(g.object_view(t).tapped);
            if g.has_subtype(t, "Construct") {
                assert!(has(2));
                let n = tokens.len() as i128;
                assert_eq!(stats(&g, t), (n, n));
            }
        }
    }
}
#[test]
fn reconstruction_privately_deploys_only_eligible_cards_in_its_top_seven_up_to_x() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ids = [
        "Island",
        "Opt",
        "Plains",
        "Gingerbrute",
        "Short Bow",
        "Hill Giant",
        "Grizzly Bears",
    ]
    .map(|n| put(&mut g, p, n, Zone::Library));
    let spell = put(&mut g, p, "Kayla's Reconstruction", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    resolve(&mut g);
    assert!(
        g.observe(p.other())
            .library_selection
            .as_ref()
            .is_none_or(|v| v.remaining.is_empty())
    );
    for i in [0, 1, 5] {
        reject(&mut g, Action::SelectLibrary { card: ids[i] });
    }
    act(&mut g, Action::SelectLibrary { card: ids[4] });
    act(&mut g, Action::SelectLibrary { card: ids[6] });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    for (i, id) in ids.into_iter().enumerate() {
        assert_eq!(
            g.object_view(id).zone,
            if i == 4 || i == 6 {
                Zone::Battlefield
            } else {
                Zone::Library
            }
        );
    }
}
#[test]
fn sylex_exiles_as_a_cost_finds_a_planeswalker_then_leaves_six_lands_per_player() {
    let p = Player::P0;
    let mut g = scenario(p);
    let sylex = put(&mut g, p, "Urza's Sylex", Zone::Battlefield);
    let walker = put(&mut g, p, "Ajani, Caller of the Pride", Zone::Library);
    let mine: Vec<_> = (0..7)
        .map(|_| put(&mut g, p, "Forest", Zone::Battlefield))
        .collect();
    let theirs = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let creature = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mut upkeep = g.clone();
    upkeep.state.step = Step::Upkeep;
    reject(
        &mut upkeep,
        Action::AnnounceActivate {
            card: sylex,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    activate(&mut g, sylex, 0, None);
    assert_eq!(g.object_view(sylex).zone, Zone::Exile);
    resolve(&mut g);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    act(&mut g, Action::ChooseSearch { card: walker });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    assert_eq!(g.object_view(walker).zone, Zone::Hand);
    resolve(&mut g);
    for &land in mine[..6].iter().chain([&theirs]) {
        let object = g.object_ref(land);
        act(&mut g, Action::ChooseEffectObject { object });
    }
    settle(&mut g);
    for &land in mine[..6].iter().chain([&theirs]) {
        assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    }
    for id in [mine[6], creature] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}
#[test]
fn teferis_three_loyalty_abilities_and_spirit_track_actual_draws() {
    let p = Player::P0;
    let mut g = scenario(p);
    let walker = put(&mut g, p, "Teferi, Temporal Pilgrim", Zone::Hand);
    cast(&mut g, walker, None);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
    let mut drawing = g.clone();
    activate(&mut drawing, walker, 0, None);
    settle(&mut drawing);
    assert_eq!(drawing.hand_count(p), 1);
    assert_eq!(drawing.counter_count(walker, CounterKind::Loyalty), 5);
    let mut spirit = g.clone();
    activate(&mut spirit, walker, 1, None);
    settle(&mut spirit);
    let token = spirit.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&spirit, token), (2, 2));
    assert!(spirit.keywords(token).contains(Keywords::VIGILANCE));
    spirit.draw(p);
    spirit.prepare_triggers();
    while !spirit.state.stack.is_empty() || !matches!(spirit.state.pending, Pending::Priority) {
        choose(&mut spirit, |a| {
            matches!(a, Action::PutTrigger { .. } | Action::Pass)
        });
    }
    assert_eq!(stats(&spirit, token), (3, 3));
    assert_eq!(spirit.counter_count(walker, CounterKind::Loyalty), 3);
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let kept_land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let stolen = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.record_control(g.object_ref(stolen), p.other(), None);
    g.add_counter(walker, CounterKind::Loyalty, 8);
    activate(&mut g, walker, 2, Some(Target::Player(p.other())));
    resolve(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    let object = g.object_ref(land);
    act(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(g.object_view(kept_land).zone, Zone::Battlefield);
    assert!(g.state.players[p.index()].library.contains(&stolen));
}

#[test]
fn hurkyl_checks_preexisting_cast_history_and_limits_each_revealed_card_type() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mut empty = g.clone();
    put(&mut empty, p, "Hurkyl, Master Wizard", Zone::Battlefield);
    empty.begin_step(Step::End);
    empty.prepare_triggers();
    assert!(empty.state.stack.is_empty());
    let artifact = put(&mut g, p, "Short Bow", Zone::Hand);
    cast(&mut g, artifact, None);
    settle(&mut g);
    let instant = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, instant, Some(Target::Player(p.other())));
    settle(&mut g);
    put(&mut g, p, "Hurkyl, Master Wizard", Zone::Battlefield);
    let ids = [
        "Forest",
        "Grizzly Bears",
        "Shock",
        "Gingerbrute",
        "Short Bow",
    ]
    .map(|name| put(&mut g, p, name, Zone::Library));
    g.begin_step(Step::End);
    g.prepare_triggers();
    resolve(&mut g);
    let revealed = g.observe(p.other()).library_selection.unwrap();
    assert!(revealed.public);
    assert_eq!(revealed.remaining.len(), 5);
    reject(&mut g, Action::SelectLibrary { card: ids[1] });
    act(&mut g, Action::SelectLibrary { card: ids[3] });
    reject(&mut g, Action::SelectLibrary { card: ids[4] });
    act(&mut g, Action::SelectLibrary { card: ids[2] });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    for i in [2, 3] {
        assert_eq!(g.object_view(ids[i]).zone, Zone::Hand);
    }
}

#[test]
fn used_free_cast_permissions_are_indexed_once_per_priority_query() {
    let player = Player::P0;
    for n in [16, 128] {
        let mut game = scenario(player);
        for _ in 0..n {
            let source = put(
                &mut game,
                player,
                "One with the Multiverse",
                Zone::Battlefield,
            );
            let permission = game.object_ref(source);
            game.state
                .used_free_hand_permissions
                .get_or_insert_default()
                .push(permission);
        }
        Game::take_membership_work();
        assert!(game.limited_free_hand_permissions(player).is_empty());
        let (entries, lookups) = Game::take_membership_work();
        assert_eq!((entries, lookups), (n, n));
        let last = game
            .state
            .used_free_hand_permissions
            .as_mut()
            .unwrap()
            .pop()
            .unwrap();
        assert_eq!(
            game.limited_free_hand_permissions(player),
            vec![(last, true)]
        );
    }
}

#[test]
fn multiverse_shares_one_free_cast_between_hand_and_top_and_allows_a_top_land() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "One with the Multiverse", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let artifact = put(&mut g, p, "Short Bow", Zone::Library);
    let land = put(&mut g, p, "Island", Zone::Library);
    assert!(g.observe(p).known_library_top[p.index()].is_some());
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
    act(&mut g, Action::PlayLand { card: land });
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    let free = |card| Action::AnnounceFreeFromPermission {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        permission: g.object_ref(source),
    };
    let free_bear = free(bear);
    let free_artifact = free(artifact);
    let mut branch = g.clone();
    act(&mut branch, free_bear.clone());
    pay(&mut branch);
    settle(&mut branch);
    reject(&mut branch, free_artifact.clone());
    g.state.players[p.index()].mana = [0; 6];
    act(&mut g, free_artifact);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Battlefield);
    reject(&mut g, free_bear);
}
#[test]
fn temporal_anchor_scries_on_upkeep_and_only_its_controller_can_play_linked_exiles_on_their_turn() {
    let p = Player::P1;
    let mut g = scenario(p);
    let anchor = put(&mut g, p, "The Temporal Anchor", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Library);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Library);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    resolve(&mut g);
    assert!(g.observe(p.other()).library_choice.is_none());
    for card in [land, creature] {
        act(
            &mut g,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Bottom,
            },
        );
    }
    assert_eq!(
        g.state
            .stack
            .last()
            .unwrap()
            .scried_to_bottom
            .unwrap()
            .get(),
        2
    );
    settle(&mut g);
    for id in [land, creature] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    g.state.step = Step::Main1;
    let mut gone = g.clone();
    gone.move_object(anchor, Zone::Hand);
    reject(&mut gone, Action::PlayLand { card: land });
    let mut offturn = g.clone();
    offturn.state.active = p.other();
    reject(&mut offturn, Action::AnnounceExile { card: creature });
    act(&mut g, Action::PlayLand { card: land });
    act(&mut g, Action::AnnounceExile { card: creature });
    pay(&mut g);
    settle(&mut g);
    for id in [land, creature] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    }
}
