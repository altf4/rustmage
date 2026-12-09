use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn oil(game: &Game, id: CardId) -> u64 {
    game.counter_count(id, CounterKind::Oil)
}

fn cast_permanent(game: &mut Game, p: Player, name: &str) -> CardId {
    let source = put(game, p, name, Zone::Hand);
    cast(game, source, None);
    passes(game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield, "{name}");
    source
}

fn activation(card: CardId, ability: u16, amount: u64) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: if amount == 0 {
            Counters::default()
        } else {
            Counters::of(CounterKind::Oil, amount)
        },
    }
}

fn select_target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn one_green_oil_scrapgorger_tap_mana_exiles_and_crosses_live_threshold() {
    let p = Player::P1;
    for removes_target in [false, true] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Armored Scrapgorger", Zone::Battlefield);
        let victim = put(&mut game, p.other(), "Shock", Zone::Graveyard);
        game.add_counter(source, CounterKind::Oil, 2);
        assert_eq!(stats(&game, source), (0, 3));
        let old = game.state.players[p.index()].mana[1];
        act(
            &mut game,
            Action::ActivateMana {
                card: source,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: [0, 1, 0, 0, 0, 0],
            },
        );
        assert_eq!(game.state.players[p.index()].mana[1], old + 1);
        assert!(game.object_view(source).tapped);
        if game.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(victim),
        }) {
            select_target(&mut game, victim);
        }
        if removes_target {
            game.move_object(victim, Zone::Hand);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(victim).zone,
            if removes_target {
                Zone::Hand
            } else {
                Zone::Exile
            }
        );
        assert_eq!(oil(&game, source), if removes_target { 2 } else { 3 });
        assert_eq!(
            stats(&game, source),
            if removes_target { (0, 3) } else { (3, 3) }
        );
    }
}

#[test]
fn one_green_oil_spinoderm_switches_keywords_and_sacrifices_at_zero() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = cast_permanent(&mut game, p, "Evolved Spinoderm");
    assert_eq!(oil(&game, source), 4);
    for after in [3, 2, 1, 0] {
        assert_eq!(
            game.object_view(source)
                .keywords
                .contains(Keywords::HEXPROOF),
            after >= 2
        );
        assert_eq!(
            game.object_view(source)
                .keywords
                .contains(Keywords::TRAMPLE),
            after < 2
        );
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(oil(&game, source), after);
        assert_eq!(
            game.object_view(source).zone,
            if after > 0 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn one_green_oil_adaptive_rechecks_greater_power_or_toughness_on_resolution() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = cast_permanent(&mut game, p, "Evolving Adaptive");
    assert_eq!(oil(&game, source), 1);
    assert_eq!(stats(&game, source), (1, 1));
    let _ = cast_permanent(&mut game, p, "Llanowar Elves");
    assert!(
        game.state.stack.is_empty(),
        "equal entry should not trigger"
    );
    let _ = cast_permanent(&mut game, p, "Grizzly Bears");
    assert_eq!(game.state.stack.len(), 1);
    let mut grown = game.clone();
    game.add_counter(source, CounterKind::Oil, 1);
    settle(&mut game);
    assert_eq!(
        oil(&game, source),
        2,
        "now equal fails the intervening check"
    );
    settle(&mut grown);
    assert_eq!(oil(&grown, source), 2);
    assert_eq!(stats(&grown, source), (2, 2));
    let _ = cast_permanent(&mut grown, p, "Aegis Turtle");
    settle(&mut grown);
    assert_eq!(oil(&grown, source), 3, "greater toughness alone");
    assert_eq!(stats(&grown, source), (3, 3));
}

#[test]
fn one_green_oil_incubation_pays_all_costs_and_makes_colorless_artifact_golem() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = cast_permanent(&mut game, p, "Incubation Sac");
    assert_eq!(oil(&game, source), 3);
    game.state.step = Step::Upkeep;
    reject(&mut game, activation(source, 0, 1));
    game.state.step = Step::Main1;
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut game, activation(source, 0, 1));
    pay(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(oil(&game, source), 2);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    let token = game
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.is_token())
        .unwrap();
    assert_eq!((token.power, token.toughness, token.colors), (3, 3, 0));
    assert_eq!(token.kinds & 17, 17);
    assert!(token.has_subtype("Golem") && token.has_subtype("Phyrexian"));
    reject(&mut game, activation(source, 0, 1));
}

#[test]
fn one_green_oil_mantis_pays_for_untap_and_temporary_growth_or_declines() {
    let p = Player::P0;
    for spends in [false, true] {
        let mut game = scenario(p);
        let source = cast_permanent(&mut game, p, "Lattice-Blade Mantis");
        assert_eq!(oil(&game, source), 2);
        game.state.objects[source as usize].summoning_sick = false;
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        passes(&mut game);
        assert!(game.object_view(source).tapped);
        act(&mut game, Action::ChooseOptional { accept: spends });
        assert_eq!(oil(&game, source), 2 - u64::from(spends));
        assert_eq!(game.object_view(source).tapped, !spends);
        assert_eq!(stats(&game, source), if spends { (5, 4) } else { (4, 3) });
    }
}

#[test]
fn one_green_oil_troll_always_gains_life_and_checks_any_owned_oil_permanent() {
    let p = Player::P1;
    for controls_oil in [false, true] {
        let mut game = scenario(p);
        let owner = if controls_oil { p } else { p.other() };
        let witness = put(&mut game, owner, "Candy Trail", Zone::Battlefield);
        game.add_counter(witness, CounterKind::Oil, 1);
        let top = game.top_library_card(p).unwrap();
        let _ = cast_permanent(&mut game, p, "Oil-Gorger Troll");
        settle(&mut game);
        assert_eq!(game.observe(p).players[p.index()].life, 23);
        assert_eq!(
            game.object_view(top).zone,
            if controls_oil {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
    }
}

#[test]
fn one_green_oil_steward_targets_either_side_with_costs_paid_before_resolution() {
    let p = Player::P1;
    for removes_target in [false, true] {
        let mut game = scenario(p);
        let source = cast_permanent(&mut game, p, "Predation Steward");
        let target = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        assert_eq!(oil(&game, source), 2);
        game.state.objects[source as usize].summoning_sick = false;
        game.state.step = Step::Upkeep;
        reject(&mut game, activation(source, 0, 1));
        game.state.step = Step::Main1;
        act(&mut game, activation(source, 0, 1));
        select_target(&mut game, target);
        pay(&mut game);
        if removes_target {
            game.move_object(target, Zone::Hand);
        }
        settle(&mut game);
        assert!(game.object_view(source).tapped);
        assert_eq!(oil(&game, source), 1);
        if !removes_target {
            assert_eq!(stats(&game, target), (4, 4));
        }
    }
}

#[test]
fn one_green_oil_cultivator_taps_for_oil_then_spends_it_to_untap_opposing_land() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Rustvine Cultivator", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Mountain", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    reject(&mut game, activation(source, 1, 1));
    act(&mut game, activation(source, 0, 0));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(oil(&game, source), 1);
    game.state.objects[source as usize].tapped = false;
    act(&mut game, activation(source, 1, 1));
    select_target(&mut game, land);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(oil(&game, source), 0);
    assert!(!game.object_view(land).tapped);
}
