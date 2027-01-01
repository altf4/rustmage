//! Reprints whose earlier coverage used typed comparisons or only ordinary mana.
use crate::support::*;
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn pay_target(g: &mut Game, id: CardId) {
    act(g, target(id));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}

#[test]
fn white_convoke_reprints_tap_colored_and_off_color_creatures_for_their_full_costs() {
    for (name, generic, white) in [
        ("Ephemeral Shields", 1, 1),
        ("Meditation Puzzle", 3, 2),
        ("Triplicate Spirits", 4, 2),
    ] {
        let mut g = scenario(P);
        let cat = put(&mut g, P, "Ajani's Pridemate", Zone::Battlefield);
        let mut donors = vec![(cat, ConvokeContribution::White)];
        if white == 2 {
            let lion = put(&mut g, P, "Savannah Lions", Zone::Battlefield);
            donors.push((lion, ConvokeContribution::White));
        }
        for _ in 0..generic {
            let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            donors.push((bear, ConvokeContribution::Generic));
        }
        let card = put(&mut g, P, name, Zone::Hand);
        g.state.players[P.index()].mana = [0; 6];
        act(&mut g, Action::AnnounceCast { card });
        if white == 1 {
            act(&mut g, target(cat));
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            }
        }
        act(&mut g, Action::BeginConvoke);
        for &(id, contribution) in &donors {
            let object = g.object_ref(id);
            act(
                &mut g,
                Action::ChooseConvoker {
                    object,
                    contribution,
                },
            );
        }
        pay(&mut g);
        assert!(
            donors.iter().all(|(id, _)| g.object_view(*id).tapped),
            "{name}"
        );
        settle(&mut g);
        match name {
            "Ephemeral Shields" => {
                let removal = put(&mut g, P, "Murder", Zone::Hand);
                g.state.players[P.index()].mana = [8; 6];
                cast(&mut g, removal, Some(Target::Card(cat)));
                settle(&mut g);
                assert!(g.on_battlefield(cat));
                assert!(g.keywords(cat).contains(Keywords::INDESTRUCTIBLE));
                g.finish_cleanup();
                assert!(!g.keywords(cat).contains(Keywords::INDESTRUCTIBLE));
            }
            "Meditation Puzzle" => {
                assert_eq!(g.state.players[P.index()].life, 28);
                assert_eq!(stats(&g, cat), (3, 3));
            }
            "Triplicate Spirits" => {
                let tokens: Vec<_> = g.controlled_token_ids(P).collect();
                assert_eq!(tokens.len(), 3);
                for token in tokens {
                    let view = g.object_view(token);
                    assert_eq!(stats(&g, token), (1, 1));
                    assert_eq!(view.colors, colors::WHITE);
                    assert!(view.has_subtype("Spirit"));
                    assert!(view.keywords.contains(Keywords::FLYING));
                }
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn pillar_checks_toughness_at_announcement_and_resolution() {
    let mut g = scenario(P);
    let below = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let exact = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
    let card = put(&mut g, P, "Pillar of Light", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, target(below));
    pay_target(&mut g, exact);
    let mut smaller = g.clone();
    let shrink = put(&mut smaller, P, "Turn to Frog", Zone::Hand);
    cast(&mut smaller, shrink, Some(Target::Card(exact)));
    settle(&mut smaller);
    assert!(smaller.on_battlefield(exact));
    assert_eq!(stats(&smaller, exact), (1, 1));
    settle(&mut g);
    assert_eq!(g.object_view(exact).zone, Zone::Exile);
}

#[test]
fn offering_gains_four_for_a_legal_artifact_or_enchantment_even_if_indestructible() {
    for (name, zone) in [
        ("Mind Stone", Zone::Graveyard),
        ("Glorious Anthem", Zone::Graveyard),
        ("Darksteel Citadel", Zone::Battlefield),
    ] {
        let mut g = scenario(Q);
        let permanent = put(&mut g, P, name, Zone::Battlefield);
        let creature = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let card = put(&mut g, Q, "Solemn Offering", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, target(creature));
        pay_target(&mut g, permanent);
        let mut stale = g.clone();
        stale.move_object(permanent, Zone::Exile);
        stale.move_object(permanent, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stale.state.players[Q.index()].life, 20, "{name}");
        assert!(stale.on_battlefield(permanent));
        settle(&mut g);
        assert_eq!(g.object_view(permanent).zone, zone, "{name}");
        assert_eq!(g.state.players[Q.index()].life, 24, "{name}");
        assert_eq!(g.state.players[P.index()].life, 20, "{name}");
    }
}

#[test]
fn missionaries_keep_their_trigger_and_void_snare_returns_the_stolen_cleric_to_its_owner() {
    let mut g = scenario(P);
    let cleric = put(&mut g, P, "Tireless Missionaries", Zone::Hand);
    cast(&mut g, cleric, None);
    pass_pair(&mut g);
    assert_eq!(stats(&g, cleric), (2, 3));
    assert_eq!(g.state.players[P.index()].life, 20);
    let mut departed = g.clone();
    let bounce = put(&mut departed, P, "Unsummon", Zone::Hand);
    cast(&mut departed, bounce, Some(Target::Card(cleric)));
    settle(&mut departed);
    assert_eq!(departed.object_view(cleric).zone, Zone::Hand);
    assert_eq!(departed.state.players[P.index()].life, 23);

    g.change_controller(g.object_ref(cleric), Q);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 23);
    assert_eq!(g.state.players[Q.index()].life, 20);
    let land = put(&mut g, Q, "Darksteel Citadel", Zone::Battlefield);
    let card = put(&mut g, P, "Void Snare", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, target(land));
    pay_target(&mut g, cleric);
    let mut stale = g.clone();
    stale.move_object(cleric, Zone::Graveyard);
    stale.move_object(cleric, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(cleric));
    settle(&mut g);
    let view = g.object_view(cleric);
    assert_eq!((view.zone, view.owner, view.controller), (Zone::Hand, P, P));
}

fn attack(g: &mut Game, card: CardId) {
    g.begin_step(Step::BeginCombat);
    g.give_priority();
    pass_pair(g);
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
}

#[test]
fn amphin_pathmage_stops_new_blocks_but_does_not_undo_a_legal_block() {
    let mut g = scenario(P);
    let mage = put(&mut g, P, "Amphin Pathmage", Zone::Battlefield);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let grant = |game: &mut Game| {
        game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 2];
        act(
            game,
            Action::AnnounceActivate {
                card: mage,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay_target(game, attacker);
        assert_eq!(game.state.players[P.index()].mana, [0; 6]);
        settle(game);
    };
    attack(&mut g, attacker);
    let action = Action::Block { blocker, attacker };
    let mut early = g.clone();
    grant(&mut early);
    pass_pair(&mut early);
    reject(&mut early, action.clone());
    pass_pair(&mut g);
    act(&mut g, action);
    act(&mut g, Action::FinishBlockers);
    grant(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(attacker).damage, 2);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

#[test]
fn welkin_tern_only_blocks_flyers_and_divine_verdict_can_destroy_the_blocker() {
    for (name, flying) in [("Giant Spider", false), ("Air Elemental", true)] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let blocker = put(&mut g, Q, "Welkin Tern", Zone::Battlefield);
        let spare = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        assert_eq!(stats(&g, blocker), (2, 1));
        assert!(g.keywords(blocker).contains(Keywords::FLYING));
        attack(&mut g, attacker);
        pass_pair(&mut g);
        let action = Action::Block { blocker, attacker };
        if !flying {
            reject(&mut g, action);
            act(
                &mut g,
                Action::Block {
                    attacker,
                    blocker: spare,
                },
            );
            continue;
        }
        act(&mut g, action);
        act(&mut g, Action::FinishBlockers);
        let card = put(&mut g, P, "Divine Verdict", Zone::Hand);
        g.state.players[P.index()].mana = [8; 6];
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, target(spare));
        pay_target(&mut g, blocker);
        settle(&mut g);
        assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
        pass_pair(&mut g);
        assert_eq!(g.state.players[Q.index()].life, 20);
    }
}
