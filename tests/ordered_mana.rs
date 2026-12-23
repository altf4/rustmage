//! Ordered mana payments must use the grants live when the mana clause is chosen.
use crate::support::*;
use rustmage_core::cards::{CounterKind, Counters, Mana};
use rustmage_core::engine::*;

#[path = "support/iko.rs"]
mod iko;
use iko::{aim, branch};

const IRONHEART: &str = "Ironheart, Clever Champion";

fn clause(g: &mut Game, wanted: CastCostClause) {
    let costs = g.observe(g.actor().unwrap()).cast_costs.unwrap();
    let index = costs
        .clauses
        .iter()
        .position(|r| !r.paid && r.clause == wanted)
        .unwrap();
    branch(
        g,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

fn ordinary(g: &mut Game, payment: Mana) {
    let pay = Action::PayCosts { payment };
    // Raw PayCosts validates the domain directly. Also exercise the full visitor.
    assert_eq!(g.legal_actions(), [Action::Concede, pay.clone()]);
    assert_eq!(
        g.state.pending,
        Pending::PayCosts {
            player: g.actor().unwrap()
        }
    );
    assert!(g.state.announcing.as_ref().unwrap().convoke.is_none());
    assert!(g.improvise_choice().is_none());
    reject(g, Action::BeginImprovise);

    // Independently check the visitor against the original inconsistent prompt.
    let mut stale = g.clone();
    stale.state.pending = Pending::Improvise {
        player: g.actor().unwrap(),
    };
    assert_eq!(stale.legal_actions(), g.legal_actions());
    branch(g, pay);
}

#[test]
fn opposing_ironheart_cannot_improvise_gristle_glutton_in_either_cost_order() {
    let p = Player::P1;
    let mut start = scenario(p);
    start.state.players[p.index()].mana = [0; 6];
    put(&mut start, p.other(), IRONHEART, Zone::Battlefield);
    let card = put(&mut start, p, "Gristle Glutton", Zone::Battlefield);
    let object = start.object_ref(card);
    branch(
        &mut start,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    branch(&mut start, Action::BeginOrderedCosts);
    use CastCostClause::{Additional, Mana};
    for order in [[Mana, Additional], [Additional, Mana]] {
        let mut g = start.clone();
        for cost in order {
            clause(&mut g, cost);
            if cost == Mana {
                ordinary(&mut g, [0; 6]);
            } else {
                branch(&mut g, Action::ChooseAdditionalCost { object });
            }
        }
        assert!(g.object_view(card).tapped);
        assert_eq!(g.counter_count(card, CounterKind::MinusOne), 1);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
    }
}

#[test]
fn ironheart_checks_the_caster_and_noncreature_filter_at_payment() {
    let p = Player::P0;
    let black = [0, 0, 1, 0, 0, 0];
    for (name, controller, payment, eligible) in [
        ("Bitter Triumph", p.other(), [0, 0, 2, 0, 0, 0], false),
        ("Dusk Mangler", p, [0, 0, 7, 0, 0, 0], false),
        ("Bitter Triumph", p, black, true),
    ] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = payment;
        let target = put(&mut g, controller, IRONHEART, Zone::Battlefield);
        let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
        let card = put(&mut g, p, name, Zone::Hand);
        branch(&mut g, Action::AnnounceCast { card });
        if name == "Bitter Triumph" {
            aim(&mut g, Target::Card(target));
        }
        assert_eq!(
            g.legal_actions().contains(&Action::BeginImprovise),
            eligible
        );
        branch(&mut g, Action::BeginOrderedCosts);
        clause(&mut g, CastCostClause::Mana);
        let improvise = Action::ChooseImproviser {
            object: g.object_ref(bow),
        };
        if eligible {
            assert_eq!(g.state.pending, Pending::Improvise { player: p });
            assert!(!g.improvise_choice().unwrap().can_pay);
            branch(&mut g, improvise);
            let choice = g.improvise_choice().unwrap();
            assert_eq!(choice.remaining.generic, 0);
            assert_eq!(choice.remaining.colored, black);
            assert!(!g.object_view(bow).tapped);
            branch(&mut g, Action::PayCosts { payment: black });
        } else {
            reject(&mut g, improvise);
            ordinary(&mut g, payment);
        }
        assert_eq!(g.object_view(bow).tapped, eligible);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        clause(&mut g, CastCostClause::Additional);
        branch(&mut g, Action::ChooseAdditionalLife);
        assert_eq!(g.state.stack.len(), 1);
    }
}

#[test]
fn sacrificing_a_grant_or_its_suppressor_changes_the_mana_prompt() {
    let p = Player::P0;
    let black = [0, 0, 1, 0, 0, 0];
    for suppressed in [false, true] {
        let mut g = scenario(p);
        let payment = if suppressed {
            black
        } else {
            [0, 0, 2, 0, 0, 0]
        };
        g.state.players[p.index()].mana = payment;
        let binder = put(&mut g, p, "Tishana's Tidebinder", Zone::Battlefield);
        let grant = put(&mut g, p, IRONHEART, Zone::Battlefield);
        let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
        let card = put(&mut g, p, "Deadly Dispute", Zone::Hand);
        let (begin, sacrifice) = if suppressed {
            // Tidebinder's already resolved ability lasts until it leaves play.
            let effect = SourceLinkedEffectView {
                source: g.object_ref(binder),
                recipient: g.object_ref(grant),
                controller: p,
                kind: SourceLinkedEffectKind::RemoveAbilities,
                timestamp: g.next_role_timestamp(),
            };
            g.state
                .roles
                .get_or_insert_default()
                .source_linked_effects
                .push(effect);
            (Action::BeginOrderedCosts, binder)
        } else {
            // A potential provider remains after our own has been sacrificed.
            put(&mut g, p.other(), IRONHEART, Zone::Battlefield);
            (Action::BeginImprovise, grant)
        };
        branch(&mut g, Action::AnnounceCast { card });
        assert_eq!(
            g.legal_actions().contains(&Action::BeginImprovise),
            !suppressed
        );
        branch(&mut g, begin);
        assert!(g.state.announcing.as_ref().unwrap().convoke.is_none());
        clause(&mut g, CastCostClause::Additional);
        let object = g.object_ref(sacrifice);
        branch(&mut g, Action::ChooseAdditionalCost { object });
        assert_eq!(g.object_view(sacrifice).zone, Zone::Graveyard);
        clause(&mut g, CastCostClause::Mana);
        if suppressed {
            assert_eq!(g.state.pending, Pending::Improvise { player: p });
            let object = g.object_ref(bow);
            branch(&mut g, Action::ChooseImproviser { object });
            branch(&mut g, Action::PayCosts { payment: black });
        } else {
            ordinary(&mut g, payment);
        }
        assert_eq!(g.object_view(bow).tapped, suppressed);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.state.stack.len(), 1);
    }
}
