use crate::support::*;
use rustmage as _;
use rustmage_core::cards::CounterKind;
use rustmage_core::engine::*;

#[test]
fn one_shield_prevents_the_simultaneous_combat_damage_from_both_blockers() {
    let attacker_player = Player::P0;
    let defender = attacker_player.other();
    let mut game = scenario(attacker_player);
    let captain = put(
        &mut game,
        attacker_player,
        "Captain America, Super-Soldier",
        Zone::Hand,
    );
    cast(&mut game, captain, None);
    settle(&mut game);
    // We start this combat on a later turn with the original entry counter intact.
    game.state.objects[captain as usize].summoning_sick = false;
    assert_eq!(game.counter_count(captain, CounterKind::Shield), 1);
    let first = put(&mut game, defender, "Skybeast Tracker", Zone::Battlefield);
    let second = put(&mut game, defender, "Treetop Sentries", Zone::Battlefield);
    assert_eq!(stats(&game, first), (2, 4));
    assert_eq!(stats(&game, second), (2, 4));
    while game.state.pending != Pending::Attackers {
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: captain });
    act(&mut game, Action::FinishAttackers);
    while game.state.pending != Pending::Blockers {
        act(&mut game, Action::Pass);
    }
    for blocker in [first, second] {
        act(
            &mut game,
            Action::Block {
                blocker,
                attacker: captain,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    for _ in 0..16 {
        if game.state.step == Step::CombatDamage && game.state.pending == Pending::Priority {
            break;
        }
        let action = if let Some(range) = game.damage_assignment_range() {
            // Both 2/4 blockers survive Captain America's 3 first-strike damage.
            Action::AssignDamage {
                target: range.target,
                amount: range.maximum,
            }
        } else {
            Action::Pass
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| *candidate == action)
            .expect("combat proceeds without choosing a single hit to shield");
        let mut indexed = game.clone();
        indexed
            .apply_index(game.actor().unwrap(), game.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
    }
    assert_eq!(game.state.step, Step::CombatDamage);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(
        game.object_view(captain).zone,
        Zone::Battlefield,
        "both 2-power blockers deal damage at the same time and one shield prevents all four"
    );
    assert_eq!(game.counter_count(captain, CounterKind::Shield), 0);
    assert_eq!(game.object_view(captain).damage, 0);
}

#[test]
fn shield_is_spent_once_per_recipient_even_with_unpreventable_hits() {
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let a = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let b = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    for recipient in [a, b] {
        game.add_counter(recipient, CounterKind::Shield, 2);
    }
    let hit = |source, target, preventable| DamageEvent {
        source,
        target: Target::Card(target),
        amount: 1,
        combat: false,
        preventable,
    };
    let first = game.damage_source(first);
    let second = game.damage_source(second);
    let mut hits = [
        hit(first, a, false),
        hit(first, b, true),
        hit(second, a, false),
        hit(second, a, true),
    ];
    for order in 0..2 {
        let mut branch = game.clone();
        if order == 1 {
            hits.reverse();
        }
        branch.apply_damage_batch(&hits);
        assert!(!branch.advance_replacements(false));
        assert_eq!(branch.counter_count(a, CounterKind::Shield), 1);
        assert_eq!(branch.counter_count(b, CounterKind::Shield), 1);
        assert_eq!(branch.object_view(a).damage, 2);
        assert_eq!(branch.object_view(b).damage, 0);

        branch.apply_damage_batch(&[hit(second, a, true)]);
        assert!(!branch.advance_replacements(false));
        assert_eq!(branch.counter_count(a, CounterKind::Shield), 0);
        assert_eq!(branch.object_view(a).damage, 2);
    }
}

#[test]
fn bounded_damage_order_falls_back_to_an_explicit_choice() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.add_counter(target, CounterKind::Shield, 1);
    let events = ["Bear Cub", "Hill Giant"].map(|name| {
        let id = put(&mut g, p.other(), name, Zone::Battlefield);
        DamageEvent {
            source: g.damage_source(id),
            target: Target::Card(target),
            amount: 1,
            combat: false,
            preventable: true,
        }
    });
    g.apply_damage_batch(&events);
    let mut direct = g.clone();
    assert!(!direct.advance_replacements(false));

    Game::limit_next_legality_check(0);
    assert!(g.advance_replacements(false));
    Game::take_choice_checks();
    assert_eq!(
        g.legal_actions(),
        [
            Action::Concede,
            Action::ChooseDamageEvent { index: 0 },
            Action::ChooseDamageEvent { index: 1 }
        ]
    );
    g.apply(p, Action::ChooseDamageEvent { index: 1 }).unwrap();
    assert_eq!(Game::take_choice_checks(), 0);
    for branch in [&g, &direct] {
        assert_eq!(branch.counter_count(target, CounterKind::Shield), 0);
        assert_eq!(branch.object_view(target).damage, 0);
    }
}

#[test]
fn the_damage_order_offer_survives_listing_rejection_and_restore() {
    let p = Player::P0;
    let q = p.other();
    for n in [2, 32, 128] {
        let mut g = scenario(p);
        let target = put(&mut g, q, "Fog Bank", Zone::Battlefield);
        g.add_counter(target, CounterKind::Shield, 1);
        // Only the last hit has a second prevention. Identifying that
        // fact can require a complete pass over the simultaneous hits.
        let events: Vec<_> = (0..n)
            .map(|i| {
                let id = put(&mut g, p, "Bear Cub", Zone::Battlefield);
                DamageEvent {
                    source: g.damage_source(id),
                    target: Target::Card(target),
                    amount: 1,
                    combat: i + 1 == n,
                    preventable: true,
                }
            })
            .collect();
        g.apply_damage_batch(&events);
        Game::take_choice_checks();
        assert!(g.advance_replacements(false));
        let initial = Game::take_choice_checks();
        assert!(initial > 0 && initial <= n);
        let root = g.snapshot();
        let revision = g.revision();
        let offered = g.observe(q);
        let order = offered.replacement_choice.unwrap().damage_event_order;
        assert_eq!(order.len(), n);
        assert_eq!(
            g.observe(p).replacement_choice.unwrap().damage_event_order,
            order
        );
        assert_eq!(g.legal_actions(), offered.actions);
        assert_eq!(
            Game::take_choice_checks(),
            0,
            "listing {n} hits repeated the ordering check"
        );
        assert!(matches!(
            g.apply(q, Action::ChooseDamageEvent { index: n as u32 }),
            Err(Error::IllegalAction)
        ));
        assert_eq!(g.snapshot(), root);
        assert_eq!(g.revision(), revision);
        let action = Action::ChooseDamageEvent {
            index: order.last().unwrap().index,
        };
        let index = offered
            .actions
            .iter()
            .position(|row| row == &action)
            .unwrap();
        let mut branch = g.clone();
        g.apply(q, action.clone()).unwrap();
        branch.apply_index(q, revision, index).unwrap();
        assert_eq!(g.snapshot(), branch.snapshot());
        branch.restore(&root).unwrap();
        branch.apply(q, action).unwrap();
        assert_eq!(g.snapshot(), branch.snapshot());
        assert_eq!(Game::take_choice_checks(), 0);
        assert!(g.legal_actions().contains(&Action::ChooseDamagePrevention {
            source: g.object_ref(target),
            prevention: DamagePreventionKind::CombatToRecipient
        }));
    }
}

#[test]
fn competing_combat_prevention_can_preserve_a_shield() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bank = put(&mut game, p.other(), "Fog Bank", Zone::Battlefield);
    let first = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    game.add_counter(bank, CounterKind::Shield, 1);
    game.apply_damage_batch(&[first, second].map(|id| DamageEvent {
        source: game.damage_source(id),
        target: Target::Card(bank),
        amount: 1,
        combat: true,
        preventable: true,
    }));
    assert!(game.advance_replacements(false));
    assert_eq!(game.actor(), Some(p.other()));
    let view = game.observe(p.other()).replacement_choice.unwrap();
    assert_eq!(view.damage_event_order.len(), 2);
    act(
        &mut game,
        Action::ChooseDamageEvent {
            index: view.damage_event_order[1].index,
        },
    );
    let prevent_combat = Action::ChooseDamagePrevention {
        source: game.object_ref(bank),
        prevention: DamagePreventionKind::CombatToRecipient,
    };
    act(&mut game, prevent_combat.clone());
    act(&mut game, prevent_combat);
    assert_eq!(game.counter_count(bank, CounterKind::Shield), 1);
    assert_eq!(game.object_view(bank).damage, 0);
}
