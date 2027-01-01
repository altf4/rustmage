use crate::{forks::branch, support::*};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn attack(g: &mut Game, card: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
    passes(g);
}

fn cats(g: &Game, controller: Player) -> Vec<CardId> {
    let ids: Vec<_> = g.controlled_token_ids(controller).collect();
    for &id in &ids {
        let t = g.object_view(id);
        assert!(t.is_token() && !t.tapped && t.has_subtype("Cat") && t.has_subtype("Soldier"));
        assert_eq!(
            (t.power, t.toughness, t.colors, t.kinds),
            (1, 1, colors::WHITE, CREATURE_KIND)
        );
        assert!(g.keywords(id).contains(Keywords::VIGILANCE));
    }
    ids
}

#[test]
fn brimaz_attack_chooses_a_defender_but_blocking_cats_share_the_attacker() {
    let mut g = scenario(P);
    let king = put(&mut g, P, "Brimaz, King of Oreskos", Zone::Battlefield);
    let walker = put(&mut g, Q, "Sorin, Solemn Visitor", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    attack(&mut g, king);
    let defender = CombatDefender::Planeswalker(g.object_ref(walker));
    branch(&mut g, Action::ChooseMobilizeDefender { defender });
    let ids = cats(&g, P);
    assert_eq!(ids.len(), 1);
    assert!(!g.object_view(king).tapped);
    assert_eq!(g.declared_attackers_this_turn(P), 1);
    assert!(
        g.state
            .attackers
            .iter()
            .any(|a| a.card == ids[0] && a.defender == Some(defender))
    );

    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Brimaz, King of Oreskos", Zone::Battlefield);
    put(&mut g, Q, "Anointed Procession", Zone::Battlefield);
    attack(&mut g, attacker);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    let ids = cats(&g, Q);
    assert_eq!(ids.len(), 2);
    for id in ids {
        assert!(!g.declared_block_this_combat(g.object_ref(id)));
        assert!(g.state.blocks.contains(&(id, attacker)));
    }
}

#[test]
fn brimaz_cat_enters_without_blocking_after_kiora_leaves() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Rumbling Baloth", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Brimaz, King of Oreskos", Zone::Battlefield);
    let walker = put(&mut g, Q, "Kiora, the Crashing Wave", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 2);
    let burn = put(&mut g, P, "Fated Conflagration", Zone::Hand);
    let defender = g.object_ref(walker);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(
        &mut g,
        Action::AttackPlaneswalker {
            card: attacker,
            defender,
        },
    );
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [0, 0, 0, 4, 0, 0];
    cast(&mut g, burn, Some(Target::Card(walker)));
    passes(&mut g);
    for _ in 0..2 {
        choose(&mut g, |a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Bottom,
                    ..
                }
            )
        });
    }
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(g.state.attackers[0].defender, None);
    assert_eq!(g.state.attackers[0].card, attacker);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    let ids = cats(&g, Q);
    assert_eq!(ids.len(), 1);
    assert!(g.state.blocks.contains(&(blocker, attacker)));
    assert!(!g.state.blocks.contains(&(ids[0], attacker)));
    assert!(!g.state.blocking.contains(&ids[0]));
    assert!(!g.declared_block_this_combat(g.object_ref(ids[0])));
    passes(&mut g);
    assert_eq!(g.object_view(attacker).zone, Zone::Battlefield);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn vanguard_makes_one_nonattacking_cat_for_its_controllers_cast() {
    let mut g = scenario(P);
    let guard = put(&mut g, P, "Vanguard of Brimaz", Zone::Battlefield);
    let trick = put(&mut g, P, "Mortal's Ardor", Zone::Hand);
    let enemy = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, trick, Some(Target::Card(guard)));
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(cats(&g, P).len(), 1);
    assert!(g.state.attackers.is_empty());
    assert_eq!(stats(&g, guard), (2, 2));
    settle(&mut g);
    act(&mut g, Action::Pass);
    cast(&mut g, enemy, Some(Target::Card(guard)));
    settle(&mut g);
    assert_eq!(cats(&g, P).len(), 1);
    attack(&mut g, guard);
    assert!(!g.object_view(guard).tapped);
}

#[test]
fn inspired_drum_cost_and_untap_trigger_allow_exact_payment_after_departure() {
    for (name, payment, number, subtype, size, color) in [
        (
            "God-Favored General",
            [1, 0, 0, 0, 0, 2],
            2,
            "Soldier",
            1,
            colors::WHITE,
        ),
        (
            "Aerie Worshippers",
            [0, 1, 0, 0, 0, 2],
            1,
            "Bird",
            2,
            colors::BLUE,
        ),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Battlefield);
        g.state.objects[source as usize].summoning_sick = true;
        let drum = put(&mut g, P, "Springleaf Drum", Zone::Battlefield);
        let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let champion = put(&mut g, P, "Setessan Champion", Zone::Battlefield);
        let trick = put(&mut g, P, "Crypsis", Zone::Hand);
        let production = [0, 1, 0, 0, 0, 0];
        // Crypsis spends the entire pool including the Drum mana.
        g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
        let before = g.state.players[0].mana;
        act(
            &mut g,
            Action::AnnounceMana {
                card: drum,
                ability: 0,
                counter_payment: Counters::default(),
                production,
            },
        );
        let object = g.object_ref(enemy);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        let object = g.object_ref(source);
        branch(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert!(g.object_view(drum).tapped && g.object_view(source).tapped);
        assert_eq!(g.state.players[0].mana[1], before[1] + 1);
        assert!(g.state.stack.is_empty());

        let mut untap = g.clone();
        untap.state.active = Q;
        untap.state.step = Step::End;
        untap.give_priority();
        passes(&mut untap);
        assert!(!untap.object_view(source).tapped);
        assert_eq!(untap.state.stack.len(), 1);
        untap.state.players[0].mana = payment;
        passes(&mut untap);
        branch(&mut untap, Action::DeclineResolutionMana);
        assert_eq!(untap.controlled_token_ids(P).count(), 0);

        cast(&mut g, trick, Some(Target::Card(source)));
        passes(&mut g);
        assert!(!g.object_view(source).tapped);
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(source, Zone::Graveyard);
        g.state.players[0].mana = payment;
        passes(&mut g);
        reject(
            &mut g,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 2],
            },
        );
        branch(&mut g, Action::PayResolutionMana { payment });
        assert_eq!(g.state.players[0].mana, [0; 6]);
        for _ in 0..number {
            if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
            }
        }
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(P).count(), number);
        assert_eq!(
            g.counter_count(champion, CounterKind::PlusOne) as usize,
            number
        );
        for id in g.controlled_token_ids(P) {
            let t = g.object_view(id);
            assert!(t.has_subtype(subtype) && t.is_token() && !t.tapped);
            assert_eq!(
                (t.colors, t.power, t.toughness, t.kinds),
                (color, size, size, ENCHANTMENT_KIND | CREATURE_KIND)
            );
            assert_eq!(g.keywords(id).contains(Keywords::FLYING), subtype == "Bird");
        }
    }
}

#[test]
fn phalanx_repeated_pump_includes_its_source_and_expires_at_cleanup() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Akroan Phalanx", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    assert!(g.keywords(source).contains(Keywords::VIGILANCE));
    g.state.players[0].mana = [0, 0, 0, 2, 0, 4];
    for _ in 0..2 {
        act(
            &mut g,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        branch(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, 2],
            },
        );
        settle(&mut g);
    }
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, source), (5, 3));
    assert_eq!(stats(&g, ally), (4, 2));
    for id in [late, foe] {
        assert_eq!(stats(&g, id), (2, 2));
    }
    g.state.step = Step::End;
    g.give_priority();
    passes(&mut g);
    assert_eq!(stats(&g, source), (3, 3));
    assert_eq!(stats(&g, ally), (2, 2));
}

#[test]
fn courage_prevents_first_strike_grants_but_preserves_double_strike() {
    let mut g = scenario(P);
    let ally = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let source = put(&mut g, Q, "Archetype of Courage", Zone::Battlefield);
    let double = put(&mut g, P, "Fencing Ace", Zone::Battlefield);
    let trick = put(&mut g, P, "Aerial Maneuver", Zone::Hand);
    cast(&mut g, trick, Some(Target::Card(double)));
    settle(&mut g);
    for id in [source, ally] {
        assert!(g.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
    assert!(
        g.keywords(double)
            .contains(Keywords::DOUBLE_STRIKE.union(Keywords::FLYING))
    );
    assert!(!g.keywords(double).contains(Keywords::FIRST_STRIKE));
    g.move_object(source, Zone::Graveyard);
    assert!(!g.keywords(double).contains(Keywords::FIRST_STRIKE));
    assert!(!g.keywords(ally).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn imagination_suppresses_printed_and_granted_flying_but_reach_can_block() {
    let mut g = scenario(P);
    let ground = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let griffin = put(&mut g, Q, "Griffin Dreamfinder", Zone::Battlefield);
    let spider = put(&mut g, Q, "Giant Spider", Zone::Battlefield);
    assert!(g.keywords(griffin).contains(Keywords::FLYING));
    let source = put(&mut g, P, "Archetype of Imagination", Zone::Battlefield);
    let sphinx = put(&mut g, Q, "Sphinx's Disciple", Zone::Battlefield);
    let aura = put(&mut g, Q, "Stratus Walk", Zone::Hand);
    g.state.active = Q;
    g.give_priority();
    cast(&mut g, aura, Some(Target::Card(spider)));
    settle(&mut g);
    for id in [source, ground] {
        assert!(g.keywords(id).contains(Keywords::FLYING));
    }
    for id in [griffin, sphinx, spider] {
        assert!(!g.keywords(id).contains(Keywords::FLYING));
    }
    g.state.active = P;
    g.give_priority();
    let mut combat = g.clone();
    attack(&mut combat, ground);
    reject(
        &mut combat,
        Action::Block {
            blocker: griffin,
            attacker: ground,
        },
    );
    branch(
        &mut combat,
        Action::Block {
            blocker: spider,
            attacker: ground,
        },
    );
    let mirror = put(&mut g, Q, "Archetype of Imagination", Zone::Battlefield);
    for id in [mirror, source, ground, griffin, sphinx, spider] {
        assert!(!g.keywords(id).contains(Keywords::FLYING));
    }
    let mut mirror_combat = g.clone();
    attack(&mut mirror_combat, ground);
    reject(
        &mut mirror_combat,
        Action::Block {
            blocker: spider,
            attacker: ground,
        },
    );
    g.move_object(mirror, Zone::Graveyard);
    g.move_object(source, Zone::Graveyard);
    for id in [griffin, sphinx, spider] {
        assert!(g.keywords(id).contains(Keywords::FLYING));
    }
}
