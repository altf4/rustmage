//! Cost ordering, live payment grants and choices made while paying costs.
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

fn bargain(g: &mut Game, card: CardId, prison: CardId) {
    act(g, Action::AnnounceCast { card });
    let sacrifice = Some(g.object_ref(prison));
    act(g, Action::ChooseBargain { sacrifice });
}

fn attach(g: &mut Game, host: CardId) {
    let object = g.object_ref(host);
    branch(g, Action::ChooseAuraAttachment { object });
}

#[test]
fn foreign_attachment_finishes_bargain_before_the_returned_auras_trigger() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p.other(), "Plains", Zone::Battlefield);
    let aura = put(&mut g, p.other(), "Dimensional Exile", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(land));
    let light = put(&mut g, p, "Banishing Light", Zone::Hand);
    cast(&mut g, light, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    aim(&mut g, Target::Card(aura));
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Exile);

    let first = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let own = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    let spell = put(&mut g, p, "Beseech the Mirror", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 3, 0, 0, 1];
    bargain(&mut g, spell, light);
    pay(&mut g);
    let attempt = g.observe(p).attempt.unwrap();
    assert_eq!(g.actor(), Some(p.other()));
    attach(&mut g, land);

    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.object_view(light).zone, Zone::Graveyard);
    assert!(g.state.cast_rollback.is_none());
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(Some(g.state.stack[0].id), attempt.context);
    let receipt = g.observe(p).last_attempt_outcome.unwrap();
    assert_eq!(receipt.attempt_id, attempt.attempt_id);
    assert_eq!(receipt.outcome, AttemptOutcome::Completed);
    assert!(g.observe(p.other()).last_attempt_outcome.is_none());
    assert!(g.observe(p.other()).attempt.is_none());
    assert_eq!(g.current_cast_costs_fundable(), None);
    assert_eq!(g.actor(), Some(p.other()));
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    assert_eq!(
        g.legal_actions(),
        [Action::Concede, target(first), target(second)]
    );
    reject(&mut g, target(own));
    for (selected, other) in [(first, second), (second, first)] {
        let mut child = g.clone();
        branch(&mut child, target(selected));
        assert_eq!(child.state.stack.len(), 2);
        act(&mut child, Action::Pass);
        act(&mut child, Action::Pass);
        assert_eq!(child.object_view(selected).zone, Zone::Exile);
        assert_eq!(child.object_view(other).zone, Zone::Battlefield);
        assert_eq!(child.state.stack, g.state.stack);
    }
}

#[test]
fn foreign_attachment_rechecks_casualty_after_both_players_choose() {
    let p = Player::P1;
    let mut start = scenario(p);
    let land = put(&mut start, p, "Plains", Zone::Battlefield);
    let exile = put(&mut start, p, "Dimensional Exile", Zone::Battlefield);
    start.state.objects[exile as usize].attached_to = Some(start.object_ref(land));
    let enemy = put(&mut start, p.other(), "Hill Giant", Zone::Battlefield);
    let shrink = put(&mut start, p.other(), "Unable to Scream", Zone::Battlefield);
    start.state.objects[shrink as usize].attached_to = Some(start.object_ref(enemy));
    let prison = put(&mut start, p, "Temporary Lockdown", Zone::Hand);
    cast(&mut start, prison, None);
    settle(&mut start);
    let silver = put(
        &mut start,
        p,
        "Silverquill, the Disputant",
        Zone::Battlefield,
    );
    let spell = put(&mut start, p, "Candy Grapple", Zone::Hand);
    start.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];

    // The active player chooses first. Only Silverquill can pay casualty 1.
    for active in [p.other(), p] {
        let mut root = start.clone();
        root.state.active = active;
        bargain(&mut root, spell, prison);
        act(&mut root, Action::ChooseCasualty { pay: true });
        aim(&mut root, Target::Card(enemy));
        act(&mut root, Action::TapMana { card: land });
        pay(&mut root);
        clause(&mut root, CastCostClause::Additional);
        assert_eq!(root.actor(), Some(active));
        for host in [silver, enemy] {
            let mut g = root.clone();
            for player in [active, active.other()] {
                assert_eq!(g.actor(), Some(player));
                attach(&mut g, if player == p { land } else { host });
            }
            if host == enemy {
                assert!(g.state.cast_rollback.is_some());
                assert!(!g.foreign_cast_choice_pending());
                assert!(g.state.stack.is_empty());
                assert_eq!(g.state.pending_triggers.len(), 1);
                clause(&mut g, CastCostClause::Casualty(0));
                let object = g.object_ref(silver);
                branch(&mut g, Action::PayCasualty { object });
                assert_eq!(g.object_view(spell).zone, Zone::Stack);
                assert!(g.state.cast_rollback.is_none());
                continue;
            }
            assert_eq!(g.state.pending, Pending::ManaRollback { player: p });
            assert!(g.observe(p.other()).mana_rollback.is_none());
            assert!(g.observe(p).mana_rollback.unwrap().can_keep);
            assert_eq!(g.object_view(spell).zone, Zone::Hand);
            assert_eq!(g.object_view(prison).zone, Zone::Battlefield);
            for aura in [exile, shrink] {
                assert_eq!(g.object_view(aura).zone, Zone::Exile);
            }
            for keep in [false, true] {
                let mut child = g.clone();
                branch(&mut child, Action::ChooseManaRollback { keep });
                assert_eq!(child.object_view(land).tapped, keep);
                assert!(child.state.stack.is_empty());
                assert!(child.state.pending_triggers.is_empty());
                assert_eq!(child.state.pending, Pending::Priority);
                assert_eq!(
                    child.observe(p).last_attempt_outcome.unwrap().outcome,
                    AttemptOutcome::Failed
                );
            }
        }
    }
}
