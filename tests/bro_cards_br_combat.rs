use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn activate(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
    settle(g);
}

#[test]
fn disfigure_go_for_the_throat_and_unleash_shell_distinguish_their_recipients() {
    let p = Player::P0;
    for (name, opponent_life, zone, power) in [
        ("Disfigure", 20, Zone::Battlefield, 1),
        ("Go for the Throat", 20, Zone::Graveyard, 0),
        ("Unleash Shell", 18, Zone::Graveyard, 0),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Hand);
        let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut g, p.other(), "Gingerbrute", Zone::Battlefield);
        if name == "Go for the Throat" {
            act(&mut g, Action::AnnounceCast { card: source });
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(artifact),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(victim),
                },
            );
            pay(&mut g);
        } else {
            cast(&mut g, source, Some(Target::Card(victim)));
        }
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, zone);
        assert_eq!(g.state.players[p.other().index()].life, opponent_life);
        if name == "Disfigure" {
            assert_eq!(stats(&g, victim), (power, 1));
            g.finish_cleanup();
            assert_eq!(stats(&g, victim), (3, 3));
        }
    }
}

#[test]
fn combat_tricks_grant_the_printed_stats_and_keywords_until_cleanup() {
    let p = Player::P0;
    for (name, bonus, keys, drawn) in [
        ("Moment of Defiance", (2, 1), Keywords::LIFELINK, 1),
        (
            "Whirling Strike",
            (2, 0),
            Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
            0,
        ),
    ] {
        let mut g = scenario(p);
        let actor = put(&mut g, p, "Roc Hunter", Zone::Battlefield);
        assert!(g.keywords(actor).contains(Keywords::REACH));
        let spell = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(actor)));
        settle(&mut g);
        assert_eq!(stats(&g, actor), (3 + bonus.0, 1 + bonus.1));
        assert!(g.keywords(actor).contains(keys));
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, drawn);
        g.finish_cleanup();
        assert!(!g.keywords(actor).contains(keys));
        assert_eq!(stats(&g, actor), (3, 1));
    }
    let mut g = scenario(p);
    let id = put(&mut g, p, "Fallaji Chaindancer", Zone::Battlefield);
    activate(&mut g, id);
    assert!(g.keywords(id).contains(Keywords::DOUBLE_STRIKE));
    g.finish_cleanup();
    assert!(!g.keywords(id).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn the_dragon_hits_on_entry_and_can_pump_while_the_two_prowess_creatures_trigger_on_noncreatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Tyrant of Kher Ridges", Zone::Hand);
    cast(&mut g, dragon, None);
    for _ in 0..12 {
        if g.state.players[p.other().index()].life == 16 {
            break;
        }
        choose(&mut g, |a| {
            matches!(
                a,
                Action::PutTrigger { .. } | Action::Pass | Action::FinishTargets
            ) || *a
                == Action::ChooseTarget {
                    target: Target::Player(p.other()),
                }
        });
    }
    assert_eq!(g.state.players[p.other().index()].life, 16);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    activate(&mut g, dragon);
    assert_eq!(stats(&g, dragon), (5, 5));
    let monk = put(&mut g, p, "Monastery Swiftspear", Zone::Battlefield);
    let dwarf = put(&mut g, p, "Dwarven Forge-Chanter", Zone::Battlefield);
    assert!(g.keywords(monk).contains(Keywords::HASTE));
    let bow = put(&mut g, p, "Short Bow", Zone::Hand);
    cast(&mut g, bow, None);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(stats(&g, monk), (2, 3));
    assert_eq!(stats(&g, dwarf), (2, 4));
    act(&mut g, Action::Pass);
    let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(dwarf)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::DeclineResolutionLife);
    settle(&mut g);
    assert_eq!(g.object_view(dwarf).damage, 0);
    g.finish_cleanup();
    assert_eq!(stats(&g, monk), (1, 2));
}

#[test]
fn excavation_and_opportunist_create_tapped_powerstones_in_the_printed_quantities() {
    let p = Player::P1;
    for (name, amount, gain, hit) in [
        ("Excavation Explosion", 1, 0, 3),
        ("Argothian Opportunist", 1, 0, 0),
        ("Fallaji Excavation", 3, 3, 0),
    ] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        cast(
            &mut g,
            spell,
            (hit != 0).then_some(Target::Player(p.other())),
        );
        settle(&mut g);
        let tokens: Vec<_> = g.controlled_token_ids(p).collect();
        assert_eq!(tokens.len(), amount);
        for id in tokens {
            assert_eq!(g.object_view(id).card, Card::from_catalogue_id(6972));
            assert!(g.object_view(id).tapped);
        }
        assert_eq!(g.state.players[p.index()].life, 20 + gain);
        assert_eq!(g.state.players[p.other().index()].life, 20 - hit);
    }
}

#[test]
fn burrowing_razormaw_and_conscripted_infantry_trigger_only_when_they_die() {
    let p = Player::P0;
    for (name, milled, made) in [("Burrowing Razormaw", 4, 0), ("Conscripted Infantry", 0, 1)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let start = g.state.players[p.index()].library.len();
        g.move_object(source, Zone::Graveyard);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].library.len(), start - milled);
        let tokens: Vec<_> = g.controlled_token_ids(p).collect();
        assert_eq!(tokens.len(), made);
        for id in tokens {
            assert_eq!(g.object_view(id).card, Card::from_catalogue_id(6973));
            assert_eq!(stats(&g, id), (1, 1));
        }
    }
}

#[test]
fn mill_three_creatures_recover_only_their_printed_card_type_or_get_a_counter() {
    let p = Player::P0;
    for (name, eligible) in [
        ("Ravenous Gigamole", "Hill Giant"),
        ("Tomakul Scrapsmith", "Short Bow"),
        ("Blanchwood Prowler", "Mountain"),
    ] {
        let mut g = scenario(p);
        let stale = put(&mut g, p, eligible, Zone::Graveyard);
        let card = put(&mut g, p, eligible, Zone::Library);
        let wrong = put(&mut g, p, "Shock", Zone::Library);
        put(&mut g, p, "Giant Growth", Zone::Library);
        let source = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, source, None);
        for _ in 0..12 {
            if matches!(g.state.pending, Pending::RecoverMilled { .. }) {
                break;
            }
            choose(&mut g, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
        for id in [stale, wrong] {
            let invalid = Action::RecoverMilled {
                object: Some(g.object_ref(id)),
            };
            reject(&mut g, invalid);
        }
        let mut decline = g.clone();
        act(&mut decline, Action::RecoverMilled { object: None });
        settle(&mut decline);
        assert_eq!(decline.counter_count(source, CounterKind::PlusOne), 1);
        let select = Action::RecoverMilled {
            object: Some(g.object_ref(card)),
        };
        act(&mut g, select);
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Hand);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    }
}
