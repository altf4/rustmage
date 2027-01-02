//! Flying can matter on the stack, at attack declaration, or when blockers are chosen.
use crate::{
    flows::{advance, announce_activation, checkpoint},
    forks::{aim, branch},
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Hand};
use rustmage_core::{cards::*, engine::*};

fn declare(g: &mut Game, pair: [CardId; 2]) {
    advance(g, |g| g.state.pending == Pending::Attackers);
    for card in pair {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

fn accept_draw(g: &mut Game, player: Player) {
    let draw = Action::ChooseOptional { accept: true };
    checkpoint(g, draw.clone());
    assert_eq!(g.actor(), Some(player));
    branch(g, draw);
}

#[test]
fn trained_condor_changes_blocking_without_giving_windreader_a_second_draw() {
    let mut g = scenario(P);
    let bird = put(&mut g, P, "Trained Condor", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let sphinx = put(&mut g, Q, "Windreader Sphinx", Battlefield);
    let ground = put(&mut g, Q, "Hill Giant", Battlefield);
    assert!(g.keywords(bird).contains(Keywords::FLYING));
    declare(&mut g, [bird, bear]);
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    checkpoint(&mut g, target(bear));
    reject(&mut g, target(bird));
    reject(&mut g, target(ground));
    branch(&mut g, target(bear));
    // The defender's draw trigger resolves above the attacker's grant.
    accept_draw(&mut g, Q);
    assert!(!g.keywords(bear).contains(Keywords::FLYING));
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 1);
    assert!(g.keywords(bear).contains(Keywords::FLYING));
    reject(
        &mut g,
        Action::Block {
            blocker: ground,
            attacker: bear,
        },
    );
    assert!(g.legal_actions().contains(&Action::Block {
        blocker: sphinx,
        attacker: bear
    }));
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[Q.index()].life, 16);
    g.finish_cleanup();
    assert!(!g.keywords(bear).contains(Keywords::FLYING));
    assert!(g.keywords(bird).contains(Keywords::FLYING));
}

fn grant_from_opponent(g: &mut Game, charge: CardId, bear: CardId) {
    if g.actor() == Some(P) {
        act(g, Action::Pass);
    }
    assert_eq!(g.actor(), Some(Q));
    g.state.players[Q.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(
        g,
        Action::AnnounceActivate {
            card: charge,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    g.state.players[Q.index()].mana[5] = 1;
    announce_activation(g, charge, 0);
    aim(g, Target::Card(bear));
    pay(g);
    assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
    settle(g);
    assert!(g.keywords(bear).contains(Keywords::FLYING));
}

#[test]
fn windreader_sphinx_sees_itself_and_only_early_flying_from_an_opposing_zephyr_charge() {
    for early in [false, true] {
        let mut g = scenario(P);
        let sphinx = put(&mut g, P, "Windreader Sphinx", Battlefield);
        let bear = put(&mut g, P, "Bear Cub", Battlefield);
        let charge = put(&mut g, Q, "Zephyr Charge", Battlefield);
        if early {
            grant_from_opponent(&mut g, charge, bear);
        }
        declare(&mut g, [sphinx, bear]);
        accept_draw(&mut g, P);
        if early {
            accept_draw(&mut g, P);
        } else {
            grant_from_opponent(&mut g, charge, bear);
        }
        advance(&mut g, |g| g.state.step == Step::Main2);
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            if early { 2 } else { 1 }
        );
        assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 0);
        assert_eq!(g.state.players[Q.index()].life, 15);
        g.finish_cleanup();
        assert!(!g.keywords(bear).contains(Keywords::FLYING));
        assert!(g.keywords(sphinx).contains(Keywords::FLYING));
    }
}

#[test]
fn wardens_of_evos_isle_preserve_blue_costs_and_ignore_a_battlefield_only_sliver_grant() {
    let mut g = scenario(P);
    for _ in 0..2 {
        put(&mut g, P, "Warden of Evos Isle", Battlefield);
    }
    for name in ["Wind Drake", "Zephyr Sprite"] {
        let flyer = put(&mut g, P, name, Hand);
        g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut g, Action::AnnounceCast { card: flyer });
        g.state.players[P.index()].mana = [0, 1, 0, 0, 0, 0];
        cast(&mut g, flyer, None);
        settle(&mut g);
        assert!(g.on_battlefield(flyer));
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    }
    put(&mut g, Q, "Winged Sliver", Battlefield);
    let construct = put(&mut g, P, "Sliver Construct", Hand);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, Action::AnnounceCast { card: construct });
    g.state.players[P.index()].mana[5] = 3;
    cast(&mut g, construct, None);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    settle(&mut g);
    assert!(g.keywords(construct).contains(Keywords::FLYING));

    let mut theirs = scenario(Q);
    put(&mut theirs, P, "Warden of Evos Isle", Battlefield);
    let spell = put(&mut theirs, Q, "Wind Drake", Hand);
    theirs.state.players[Q.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut theirs, Action::AnnounceCast { card: spell });
}
