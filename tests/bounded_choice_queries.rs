//! A complete menu and standalone reads must agree under the default work limit.
use crate::support::*;
use rustmage_core::cards::{CounterKind, Counters};
use rustmage_core::engine::*;

#[track_caller]
fn check_choice<D: Eq + std::fmt::Debug>(
    game: &Game,
    action: Action,
    read: fn(&Game) -> Option<D>,
    observed: fn(&Observation) -> Option<&D>,
    listed: fn(&LegalActionSpace) -> Option<&D>,
) -> D {
    let player = game.actor().unwrap();
    let view = game.observe(player);
    assert!(!view.manual_actions);
    let index = view
        .actions
        .iter()
        .position(|a| a == &action)
        .unwrap_or_else(|| panic!("missing {action:?}"));

    // Distinguish an exhausted allowance from an inapplicable choice.
    let standalone = game.check_work(|| read(game));
    let mut raw = game.clone();
    let mut indexed = game.clone();
    assert_eq!(
        (
            raw.apply(player, action.clone()),
            indexed.apply_index(player, view.revision, index)
        ),
        (Ok(()), Ok(())),
        "{action:?}, standalone {standalone:?}, observed {:?}",
        observed(&view)
    );
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.revision(), indexed.revision());

    let domain = standalone.expect("work limit").expect("active choice");
    assert_eq!(observed(&view), Some(&domain));
    let space = game.legal_action_space();
    assert!(!space.manual_actions);
    assert_eq!(listed(&space), Some(&domain));
    assert!(observed(&game.observe(player.other())).is_none());

    // Restore the decision and submit the same row at the new revision.
    indexed.restore(&game.snapshot()).unwrap();
    assert_eq!(
        indexed.apply_index(player, view.revision, index),
        Err(Error::StaleRevision)
    );
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    assert_eq!(indexed.snapshot(), raw.snapshot());

    // A nested read must still exhaust its caller's allowance and unwind cleanly.
    Game::limit_next_legality_check(0);
    assert_eq!(game.check_work(|| read(game)), None);
    assert_eq!(read(game).as_ref(), Some(&domain));
    domain
}

fn add_grants(game: &mut Game, count: usize) {
    for _ in 0..count {
        put(game, Player::P1, "Proud Wildbonder", Zone::Battlefield);
    }
}

#[test]
fn tamiyo_loyalty() {
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Tamiyo, Compleated Sage", Zone::Battlefield);
    g.set_counters(card, Counters::of(CounterKind::Loyalty, 5));
    put(&mut g, p, "Swiftfoot Boots", Zone::Graveyard);
    add_grants(&mut g, 8);
    act(
        &mut g,
        Action::AnnounceActivate {
            card,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );

    let domain = check_choice(
        &g,
        Action::ChooseSourceCounterAmount { amount: 2 },
        Game::source_counter_choice,
        |v| v.source_counter_choice.as_ref(),
        |s| s.source_counter_choice.as_ref(),
    );
    assert_eq!(domain.kind, CounterKind::Loyalty);
    assert_eq!(domain.values, Some(vec![2]));
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 1 });
}

#[test]
fn trample_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let zilortha = "Zilortha, Strength Incarnate";
    put(&mut g, p.other(), zilortha, Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Aegis Turtle", Zone::Battlefield);
    let card = put(&mut g, p, zilortha, Zone::Battlefield);
    add_grants(&mut g, 11);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for action in [
        Action::Attack { card },
        Action::FinishAttackers,
        Action::Pass,
        Action::Pass,
        Action::Block {
            attacker: card,
            blocker,
        },
        Action::FinishBlockers,
        Action::Pass,
        Action::Pass,
    ] {
        act(&mut g, action);
    }

    let target = Target::Card(blocker);
    let range = check_choice(
        &g,
        Action::AssignDamage { target, amount: 1 },
        Game::damage_assignment_range,
        |v| v.damage_assignment.as_ref(),
        |s| s.damage_assignment.as_ref(),
    );
    assert_eq!(range.target, target);
    assert_eq!((range.minimum, range.maximum), (1, 7));
    for amount in [0, 8] {
        reject(&mut g, Action::AssignDamage { target, amount });
    }
}

fn check_payment(g: &Game, action: Action) -> ManaPaymentDomain {
    check_choice(
        g,
        action,
        Game::mana_payment_domain,
        |v| v.mana_payment.as_ref(),
        |s| s.mana_payment.as_ref(),
    )
}

#[test]
fn ordinary_payment_after_final_showdown() {
    let p = Player::P0;
    // The smaller board also fits the allowance without ability reuse.
    for copies in [32, 40] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Final Showdown", Zone::Hand);
        let card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        for _ in 0..copies {
            put(&mut g, p, "Vizier of the Menagerie", Zone::Battlefield);
        }
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseMode { mode: 0 });
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        settle(&mut g);
        act(&mut g, Action::AnnounceCast { card });

        let payment = [0, 0, 0, 0, 1, 1];
        let domain = check_payment(&g, Action::PayCosts { payment });
        assert!(domain.contains(payment));
        // The Bears still require green after the Viziers lose their abilities.
        let colorless = [0, 0, 0, 0, 0, 2];
        assert!(!domain.contains(colorless));
        reject(&mut g, Action::PayCosts { payment: colorless });
    }
}

#[test]
fn synthetic_attack_payment() {
    let p = Player::P0;
    let n = 12;
    let mut g = scenario(p);
    put(&mut g, p.other(), "Archon of Absolution", Zone::Battlefield);
    let mut attackers = vec![];
    let mut helpers = vec![];
    for _ in 0..n {
        attackers.push(put(&mut g, p, "Barkweave Crusher", Zone::Battlefield));
        let id = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
        g.state.objects[id as usize].summoning_sick = true;
        helpers.push(g.object_ref(id));
    }
    let payment = [0, 0, 0, 0, 0, n];
    g.state.players[p.index()].mana = payment;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in attackers {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    for contributor in helpers {
        act(
            &mut g,
            Action::ChooseEnlist {
                contributor: Some(contributor),
            },
        );
    }

    // Isolate the payment prompt. Earlier declarations can exhaust their
    // own allowances if the Wildbonders are present from the start.
    add_grants(&mut g, 12);
    let domain = check_payment(&g, Action::PayAttackCost { payment });
    assert!(domain.contains(payment));
    reject(
        &mut g,
        Action::PayAttackCost {
            payment: [0, 0, 0, 0, 0, n - 1],
        },
    );
}
