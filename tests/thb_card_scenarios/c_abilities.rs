//! Cast and zone triggers, crew, and choosing whether a lock continues next turn.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const D: Player = Player::P1;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn arasta_creates_a_reaching_spider_above_each_opposing_instant_or_sorcery() {
    let mut g = scenario(P);
    let spider = put(&mut g, P, "Arasta of the Endless Web", Zone::Battlefield);
    assert!(g.keywords(spider).contains(Keywords::REACH));
    assert_eq!(stats(&g, spider), (3, 5));
    let own = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, own, Some(Target::Player(D)));
    settle(&mut g);
    g.state.priority = D;
    g.state.active = D;
    let creature = put(&mut g, D, "Bear Cub", Zone::Hand);
    cast(&mut g, creature, None);
    settle(&mut g);
    assert!(g.controlled_token_ids(P).next().is_none());
    for (name, target, count) in [
        ("Shock", Some(Target::Player(P)), 1),
        ("Klothys's Design", None, 2),
    ] {
        let spell = put(&mut g, D, name, Zone::Hand);
        cast(&mut g, spell, target);
        assert_eq!(g.state.stack.len(), 2);
        resolve(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Stack);
        let tokens = g.controlled_token_ids(P).collect::<Vec<_>>();
        assert_eq!(tokens.len(), count);
        for token in tokens {
            let view = g.object_view(token);
            assert_eq!(view.card, Card::from_catalogue_id(8115));
            assert_eq!(view.colors, 16);
            assert!(g.has_subtype(token, "Spider"));
            assert!(g.keywords(token).contains(Keywords::REACH));
            assert_eq!(stats(&g, token), (1, 2));
        }
        settle(&mut g);
    }
}

#[test]
fn grovedancer_checks_the_card_owner_and_all_origins_but_mills_only_one() {
    let mut g = scenario(P);
    let dancer = put(&mut g, P, "Skola Grovedancer", Zone::Battlefield);
    assert_eq!(stats(&g, dancer), (2, 2));
    let under = put(&mut g, P, "Bear Cub", Zone::Library);
    let top = put(&mut g, P, "Island", Zone::Library);
    let cost = [0, 0, 0, 0, 1, 2];
    for (victim, extra) in [(top, 1), (under, 0)] {
        g.state.players[P.index()].mana = cost;
        branch(
            &mut g,
            Action::Activate {
                card: dancer,
                ability: 0,
                payment: cost,
                target: None,
                counter_payment: Counters::default(),
            },
        );
        resolve(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(g.state.stack.len(), extra);
        if victim == top {
            assert_eq!(g.object_view(under).zone, Zone::Library);
        }
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].life, 21);
    }
    let enemy = put(&mut g, D, "Mountain", Zone::Battlefield);
    g.change_controller(g.object_ref(enemy), P);
    g.move_object(enemy, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    for origin in [Zone::Hand, Zone::Battlefield] {
        let land = put(&mut g, P, "Forest", origin);
        if origin == Zone::Battlefield {
            g.change_controller(g.object_ref(land), D);
        }
        g.move_object(land, Zone::Graveyard);
        g.prepare_triggers();
        settle(&mut g);
    }
    assert_eq!(g.state.players[P.index()].life, 23);
}

#[test]
fn lyre_rechecks_x_then_allows_keeping_or_releasing_the_untap_restriction() {
    let mut g = scenario(P);
    let lyre = put(&mut g, P, "Entrancing Lyre", Zone::Battlefield);
    let bear = put(&mut g, D, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, D, "Hill Giant", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    branch(&mut g, activate(lyre));
    reject(&mut g, Action::ChooseX { value: 1 });
    branch(&mut g, Action::ChooseX { value: 2 });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    aim(&mut g, Target::Card(bear));
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(g.object_view(lyre).tapped);
    let mut too_large = g.clone();
    too_large.add_counter(bear, CounterKind::PlusOne, 1);
    settle(&mut too_large);
    assert!(!too_large.object_view(bear).tapped);
    settle(&mut g);
    assert!(g.object_view(bear).tapped);
    g.state.active = D;
    assert!(!g.untap_active_player());
    assert!(g.object_view(bear).tapped);
    g.state.active = P;
    assert!(g.untap_active_player());
    for accept in [true, false] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseOptional { accept });
        assert_eq!(child.object_view(lyre).tapped, !accept);
        child.state.active = D;
        assert!(!child.untap_active_player());
        assert_eq!(child.object_view(bear).tapped, !accept);
    }
}

#[test]
fn chariot_crews_with_one_power_attacks_immediately_and_hits_in_first_strike() {
    let mut g = scenario(P);
    let vehicle = put(&mut g, P, "Thundering Chariot", Zone::Hand);
    cast(&mut g, vehicle, None);
    settle(&mut g);
    assert!(!g.is_creature(vehicle));
    reject(&mut g, activate(vehicle));
    let pilot = put(&mut g, P, "Moss Viper", Zone::Battlefield);
    branch(&mut g, activate(vehicle));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    reject(&mut g, Action::FinishCrew);
    let object = g.object_ref(pilot);
    branch(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    assert!(g.object_view(pilot).tapped);
    assert!(!g.is_creature(vehicle));
    settle(&mut g);
    assert_eq!(stats(&g, vehicle), (3, 3));
    assert!(
        g.keywords(vehicle).contains(
            Keywords::FIRST_STRIKE
                .union(Keywords::HASTE)
                .union(Keywords::TRAMPLE)
        )
    );
    let mut cleanup = g.clone();
    cleanup.finish_cleanup();
    assert!(!cleanup.is_creature(vehicle));
    g.begin_step(Step::BeginCombat);
    resolve(&mut g);
    branch(&mut g, Action::Attack { card: vehicle });
    act(&mut g, Action::FinishAttackers);
    resolve(&mut g);
    act(&mut g, Action::FinishBlockers);
    resolve(&mut g);
    assert_eq!(g.state.step, Step::FirstStrikeDamage);
    assert_eq!(g.state.players[D.index()].life, 17);
    resolve(&mut g);
    assert_eq!(g.state.players[D.index()].life, 17);
}
