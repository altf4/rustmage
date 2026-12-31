use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn damage(game: &mut Game, source: CardId, target: Target, combat: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target,
        amount: 1,
        preventable: true,
        combat,
    }]);
    game.prepare_triggers();
}

#[test]
fn lithomancers_focus_grows_and_protects_only_from_colorless_sources() {
    let mut game = scenario(P);
    let protect = put(&mut game, P, "Lithomancer's Focus", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let sibling = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let colorless = put(&mut game, Q, "Kozilek's Channeler", Zone::Battlefield);
    let colored = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut game, protect, Some(Target::Card(ally)));
    settle(&mut game);
    assert_eq!(stats(&game, ally), (4, 4));
    damage(&mut game, colorless, Target::Card(ally), false);
    assert_eq!(game.object_view(ally).damage, 0);
    damage(&mut game, colorless, Target::Card(sibling), true);
    damage(&mut game, colored, Target::Card(ally), true);
    assert_eq!(game.object_view(sibling).damage, 1);
    assert_eq!(game.object_view(ally).damage, 1);
    game.finish_cleanup();
    assert_eq!(stats(&game, ally), (2, 2));
    damage(&mut game, colorless, Target::Card(ally), false);
    assert_eq!(game.object_view(ally).damage, 1);
}

#[test]
fn roils_retribution_divides_five_between_attacker_and_blocker() {
    let mut game = scenario(P);
    let attacking = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    let blocking = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let idle = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let spell = put(&mut game, P, "Roil's Retribution", Zone::Hand);
    let plains = [0; 5].map(|_| put(&mut game, P, "Plains", Zone::Battlefield));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacking });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: blocking,
            attacker: attacking,
        },
    );
    act(&mut game, Action::FinishBlockers);
    for card in plains {
        act(&mut game, Action::TapMana { card });
    }
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(idle));
    act(&mut game, target(attacking));
    reject(&mut game, target(attacking));
    act(&mut game, target(blocking));
    act(&mut game, Action::FinishTargets);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    act(&mut game, Action::AllocateTargetAmount { amount: 3 });
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(blocking, Zone::Hand);
    settle(&mut game);
    settle(&mut stale);
    assert_eq!(game.object_view(attacking).damage, 2);
    assert_eq!(game.object_view(blocking).damage, 3);
    assert_eq!(stale.object_view(attacking).damage, 2);
}

#[test]
fn unified_front_ignores_colorless_spending_and_creates_one_rally_event_per_ally() {
    let mut game = scenario(P);
    let front = put(&mut game, P, "Unified Front", Zone::Hand);
    let scout = put(&mut game, P, "Lantern Scout", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: front });
    act(
        &mut game,
        Action::PayCosts {
            payment: [1, 1, 0, 0, 1, 1],
        },
    );
    passes(&mut game);
    for _ in 0..3 {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
    }
    assert_eq!(game.state.stack.len(), 3);
    let allies: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(allies.len(), 3);
    for card in allies {
        let view = game.object_view(card);
        assert!(view.has_subtype("Kor") && view.has_subtype("Ally"));
        assert_eq!((view.power, view.toughness, view.colors), (1, 1, 1));
    }
    settle(&mut game);
    assert!(game.keywords(scout).contains(Keywords::LIFELINK));
}

#[test]
fn exert_influence_checks_live_power_against_distinct_paid_colors() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Exert Influence", Zone::Hand);
    let giant = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let shrink = put(&mut game, Q, "Disfigure", Zone::Hand);
    for (payment, respond, controller) in [
        ([0, 2, 0, 0, 0, 3], false, Q),
        ([0, 2, 0, 0, 0, 3], true, P),
        ([1, 1, 1, 0, 0, 2], false, P),
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::AnnounceCast { card: spell });
        act(&mut branch, target(giant));
        act(&mut branch, Action::PayCosts { payment });
        if respond {
            act(&mut branch, Action::Pass);
            cast(&mut branch, shrink, Some(Target::Card(giant)));
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(giant).controller, controller);
        branch.finish_cleanup();
        assert_eq!(branch.object_view(giant).controller, controller);
    }
}

#[test]
fn ugins_insight_uses_the_greatest_current_friendly_permanent_before_drawing() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Ugin's Insight", Zone::Hand);
    let maximum = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let response = put(&mut game, Q, "Boomerang", Zone::Hand);
    let top = ["Island", "Plains", "Swamp"].map(|name| put(&mut game, P, name, Zone::Library));
    cast(&mut game, spell, None);
    let mut four = game.clone();
    passes(&mut four);
    assert_eq!(four.observe(P).library_choice.unwrap().remaining.len(), 4);

    act(&mut game, Action::Pass);
    cast(&mut game, response, Some(Target::Card(maximum)));
    passes(&mut game);
    passes(&mut game);
    assert!(game.observe(Q).library_choice.is_none());
    let scry = game.observe(P).library_choice.unwrap();
    assert!(!scry.surveil);
    assert_eq!(
        scry.remaining
            .iter()
            .map(|card| card.id)
            .collect::<Vec<_>>(),
        [top[2], top[1]]
    );
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    for card in scry.remaining {
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Top,
            },
        );
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
    assert!(
        top.iter()
            .all(|&card| game.object_view(card).zone == Zone::Hand)
    );
}

#[test]
fn windrider_patrol_scries_privately_only_for_combat_damage_to_a_player() {
    let mut game = scenario(P);
    let patrol = put(&mut game, P, "Windrider Patrol", Zone::Hand);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, patrol, None);
    settle(&mut game);
    assert_eq!(stats(&game, patrol), (4, 3));
    assert!(game.keywords(patrol).contains(Keywords::FLYING));
    for (recipient, combat) in [(Target::Card(creature), true), (Target::Player(Q), false)] {
        let mut branch = game.clone();
        damage(&mut branch, patrol, recipient, combat);
        assert!(branch.state.stack.is_empty());
    }
    damage(&mut game, patrol, Target::Player(Q), true);
    passes(&mut game);
    assert!(game.observe(Q).library_choice.is_none());
    let scry = game.observe(P).library_choice.unwrap();
    assert!(!scry.surveil);
    let [bottom, top] = scry.remaining.as_slice() else {
        panic!("expected to scry two")
    };
    for (card, destination) in [
        (bottom, LibraryDestination::Bottom),
        (top, LibraryDestination::Top),
    ] {
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: card.id,
                destination,
            },
        );
    }
    settle(&mut game);
    assert_eq!(game.top_library_card(P), Some(top.id));
    assert_eq!(
        game.state.players[P.index()].library.first(),
        Some(&bottom.id)
    );
}
