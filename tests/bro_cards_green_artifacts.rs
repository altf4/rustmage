use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn start(game: &mut Game, card: CardId, ability: u16) {
    let announced = activate(card, ability);
    if game.legal_actions().contains(&announced) {
        act(game, announced);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
    } else {
        let action=game.legal_actions().into_iter().find(|a|matches!(a,Action::Activate{card:id,ability:slot,..} if *id==card && *slot==ability)).unwrap();
        act(game, action);
    }
}
fn mana_action(card: CardId, payment: Mana, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment,
        production,
        counter_payment: Counters::default(),
    }
}
fn choose(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn prototype_costs_stats_and_life_follow_the_selected_profile() {
    let p = Player::P0;
    for (name, full, small, mv) in [
        ("Boulderbranch Golem", (6, 5), (3, 3), 4),
        ("Cradle Clearcutter", (3, 6), (1, 3), 3),
        ("Iron-Craw Crusher", (4, 6), (2, 5), 4),
        ("Rootwire Amalgam", (5, 5), (2, 3), 2),
        ("Rust Goliath", (10, 10), (3, 5), 5),
    ] {
        for prototype in [false, true] {
            let mut game = scenario(p);
            let source = put(&mut game, p, name, Zone::Hand);
            let original = game.object_view(source).card;
            if prototype {
                let a = Action::AnnouncePrototype {
                    card: source,
                    flash_surcharge: false,
                };
                let snap = game.snapshot();
                let mut indexed = game.clone();
                let ix = indexed
                    .legal_actions()
                    .iter()
                    .position(|v| *v == a)
                    .unwrap();
                indexed.apply_index(p, indexed.revision(), ix).unwrap();
                act(&mut game, a);
                assert_eq!(game.snapshot(), indexed.snapshot());
                indexed.restore(&snap).unwrap();
                assert_eq!(indexed.object_view(source).zone, Zone::Hand);
                pay(&mut game);
                assert_eq!(game.spell_characteristics()[0].mana_value, mv);
            } else {
                cast(&mut game, source, None);
            }
            settle(&mut game);
            let size = if prototype { small } else { full };
            assert_eq!(stats(&game, source), size);
            assert_eq!(
                game.object_view(source).colors,
                if prototype { 16 } else { 0 }
            );
            game.state.objects[source as usize].summoning_sick = false;
            match name {
                "Boulderbranch Golem" => {
                    assert_eq!(game.state.players[p.index()].life, 20 + size.0)
                }
                "Cradle Clearcutter" => {
                    let amount = u32::try_from(size.0).unwrap();
                    let before = game.state.players[p.index()].mana[4];
                    let a = mana_action(source, [0; 6], [0, 0, 0, 0, amount, 0]);
                    act(&mut game, a);
                    assert_eq!(game.state.players[p.index()].mana[4], before + amount);
                }
                "Iron-Craw Crusher" => {
                    for _ in 0..4 {
                        if game.state.pending == Pending::Attackers {
                            break;
                        }
                        act(&mut game, Action::Pass);
                    }
                    act(&mut game, Action::Attack { card: source });
                    act(&mut game, Action::FinishAttackers);
                    choose(&mut game, source);
                    settle(&mut game);
                    assert_eq!(stats(&game, source), (2 * size.0, size.1));
                }
                "Rootwire Amalgam" => {
                    start(&mut game, source, 0);
                    settle(&mut game);
                    let golem = game
                        .observe(p)
                        .objects
                        .into_iter()
                        .find(|o| o.card == Card::from_catalogue_id(6971))
                        .unwrap();
                    assert_eq!(stats(&game, golem.id), (3 * size.0, 3 * size.0));
                    assert!(golem.keywords.contains(Keywords::HASTE));
                    assert_eq!(game.object_view(source).card, original);
                    continue;
                }
                _ => assert!(
                    game.object_view(source)
                        .keywords
                        .contains(Keywords::TRAMPLE.union(Keywords::REACH))
                ),
            }
            game.move_object(source, Zone::Hand);
            assert_eq!(game.object_view(source).card, original);
        }
    }
}

#[test]
fn mask_unearths_as_an_artifact_and_makes_a_sized_golem() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mask = put(&mut g, p, "Mask of the Jadecrafter", Zone::Graveyard);
    start(&mut g, mask, 1);
    settle(&mut g);
    assert!(g.object_view(mask).exile_on_exit);
    assert!(!g.object_view(mask).is_creature());
    act(&mut g, activate(mask, 0));
    assert!(g.observe(p.other()).x_choice.is_none());
    act(&mut g, Action::ChooseX { value: 4 });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(mask).zone, Zone::Exile);
    let token = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.card == Card::from_catalogue_id(6971))
        .unwrap();
    assert_eq!(stats(&g, token.id), (4, 4));
    assert!(token.is_token());
}

#[test]
fn behemoth_simulacrum_and_thopter_apply_unearth_to_actual_cards() {
    let p = Player::P0;
    for name in [
        "Perennial Behemoth",
        "Simian Simulacrum",
        "Reconstructed Thopter",
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Graveyard);
        let land = put(&mut g, p, "Forest", Zone::Graveyard);
        start(&mut g, source, 0);
        if name == "Simian Simulacrum" {
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            choose(&mut g, source);
        }
        settle(&mut g);
        assert!(
            g.object_view(source).keywords.contains(Keywords::HASTE)
                && g.object_view(source).exile_on_exit
        );
        match name {
            "Perennial Behemoth" => {
                act(&mut g, Action::PlayLand { card: land });
                assert_eq!(g.object_view(land).zone, Zone::Battlefield);
            }
            "Simian Simulacrum" => {
                assert_eq!(g.object_view(source).counters.get(CounterKind::PlusOne), 2)
            }
            _ => assert!(g.object_view(source).keywords.contains(Keywords::FLYING)),
        }
        g.move_object(source, Zone::Hand);
        assert_eq!(g.object_view(source).zone, Zone::Exile);
    }
}

#[test]
fn ritualist_and_refractor_produce_exact_selected_mana() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Deathbloom Ritualist", Zone::Battlefield);
    put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    put(&mut g, p, "Hill Giant", Zone::Graveyard);
    put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    g.state.players[p.index()].mana = [0; 6];
    act(&mut g, mana_action(source, [0; 6], [0, 2, 0, 0, 0, 0]));
    let refractor = put(&mut g, p, "Energy Refractor", Zone::Hand);
    g.move_object(refractor, Zone::Battlefield);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    act(
        &mut g,
        mana_action(refractor, [0, 2, 0, 0, 0, 0], [0, 0, 0, 1, 0, 0]),
    );
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 1, 0, 0]);
    assert!(!g.object_view(refractor).tapped);
}

#[test]
fn workers_require_each_named_creature_and_recheck_on_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mine = put(&mut g, p, "Mine Worker", Zone::Battlefield);
    let plant = put(&mut g, p, "Power Plant Worker", Zone::Battlefield);
    let tower = put(&mut g, p, "Tower Worker", Zone::Battlefield);
    assert!(g.object_view(tower).keywords.contains(Keywords::REACH));
    let before = g.state.players[p.index()].mana[5];
    act(&mut g, mana_action(tower, [0; 6], [0, 0, 0, 0, 0, 3]));
    assert_eq!(g.state.players[p.index()].mana[5], before + 3);
    start(&mut g, mine, 0);
    let mut missing = g.clone();
    missing.move_object(tower, Zone::Hand);
    settle(&mut g);
    settle(&mut missing);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(missing.state.players[p.index()].life, 21);
    for (mut branch, expected) in [(g, 2), (missing, 0)] {
        start(&mut branch, plant, 0);
        settle(&mut branch);
        assert_eq!(stats(&branch, plant), (6, 6));
        assert_eq!(
            branch.object_view(plant).counters.get(CounterKind::PlusOne),
            expected
        );
        reject(&mut branch, activate(plant, 0));
    }
}
