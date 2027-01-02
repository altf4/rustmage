//! Target groups chosen up front and decisions made between halves.
use crate::{
    dgm_split_effects_cards::{paid_split, split_action},
    forks::branch,
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use SplitHalf::{Both, Left, Right};
use Target::{Card as Object, Player as Seat};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

const DOWN: &str = "Down // Dirty";
const FAR: &str = "Far // Away";
const FLESH: &str = "Flesh // Blood";
const GIVE: &str = "Give // Take";

#[test]
fn down_discards_privately_before_dirty_returns_the_preselected_card() {
    for (half, player, cost) in [(Left, Q, [0, 0, 1, 0, 0, 3]), (Both, P, [0, 0, 1, 0, 1, 5])] {
        let mut g = scenario(P);
        let [first, second, saved] =
            ["Shock", "Island", "Mountain"].map(|name| put(&mut g, player, name, Hand));
        let other = put(&mut g, player.other(), "Bear Cub", Hand);
        let old = put(&mut g, P, "Forest", Graveyard);
        let targets = [Seat(player), Object(old)];
        paid_split(
            &mut g,
            DOWN,
            half,
            cost,
            &targets[..if half == Both { 2 } else { 1 }],
        );
        passes(&mut g);
        assert_eq!(g.actor(), Some(player));
        reject(&mut g, Action::Discard { card: other });
        branch(&mut g, Action::Discard { card: second });
        assert_eq!(g.object_view(old).zone, Graveyard);
        assert_eq!(g.observe(player).effect_discards, [second]);
        let hidden = g.observe(player.other());
        assert!(hidden.effect_discards.is_empty());
        assert!(
            hidden
                .objects
                .iter()
                .all(|o| ![first, second, saved].contains(&o.id))
        );
        branch(&mut g, Action::Discard { card: first });
        settle(&mut g);
        for id in [first, second] {
            assert_eq!(g.object_view(id).zone, Graveyard);
        }
        assert_eq!(g.object_view(saved).zone, Hand);
        assert_eq!(
            g.object_view(old).zone,
            if half == Both { Hand } else { Graveyard }
        );
        assert_eq!(g.state.players[player.index()].cards_discarded_this_turn, 2);
    }
}

#[test]
fn dirty_needs_a_card_already_in_your_graveyard_and_down_handles_short_hands() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, DOWN, Hand);
    let foreign = put(&mut g, Q, "Shock", Graveyard);
    let only = put(&mut g, P, "Plains", Hand);
    reject(&mut g, split_action(spell, Both));
    let own = put(&mut g, P, "Opt", Graveyard);
    act(&mut g, split_action(spell, Both));
    act(&mut g, Action::ChooseTarget { target: Seat(P) });
    reject(&mut g, target_card(foreign));
    reject(&mut g, target_card(only));
    act(&mut g, target_card(own));
    pay(&mut g);
    g.move_object(own, Exile);
    passes(&mut g);
    act(&mut g, Action::Discard { card: only });
    settle(&mut g);
    assert_eq!(g.hand_count(P), 0);
    assert_eq!(g.object_view(only).zone, Graveyard);

    paid_split(&mut g, DOWN, Right, [0, 0, 0, 0, 1, 2], &[Object(only)]);
    settle(&mut g);
    assert_eq!(g.object_view(only).zone, Hand);
    assert_eq!(g.object_view(foreign).zone, Graveyard);
}

#[test]
fn far_returns_to_owner_before_away_asks_the_player_to_sacrifice() {
    for (half, cost) in [
        (Left, [0, 1, 0, 0, 0, 1]),
        (Right, [0, 0, 1, 0, 0, 2]),
        (Both, [0, 1, 1, 0, 0, 3]),
    ] {
        let mut g = scenario(P);
        let stolen = put(&mut g, P, "Hill Giant", Battlefield);
        g.change_controller(g.object_ref(stolen), Q);
        let scout = put(&mut g, Q, "Gladecover Scout", Battlefield);
        let survivor = put(&mut g, Q, "Bear Cub", Battlefield);
        let land = put(&mut g, Q, "Forest", Battlefield);
        let targets = [Object(stolen), Seat(Q)];
        let chosen = match half {
            Left => &targets[..1],
            Right => &targets[1..],
            Both => &targets[..],
        };
        paid_split(&mut g, FAR, half, cost, chosen);
        passes(&mut g);
        assert_eq!(g.hand_count(P), usize::from(half != Right));
        assert_eq!(g.hand_count(Q), 0);
        if half != Left {
            assert_eq!(g.actor(), Some(Q));
            let object = g.object_ref(land);
            reject(&mut g, Action::Sacrifice { object });
            let object = g.object_ref(scout);
            branch(&mut g, Action::Sacrifice { object });
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(stolen).zone,
            if half == Right { Battlefield } else { Hand }
        );
        assert_eq!(
            g.object_view(scout).zone,
            if half == Left { Battlefield } else { Graveyard }
        );
        assert!(g.on_battlefield(survivor));
    }
    let mut g = scenario(P);
    let last = put(&mut g, Q, "Hill Giant", Battlefield);
    paid_split(
        &mut g,
        FAR,
        Both,
        [0, 1, 1, 0, 0, 3],
        &[Object(last), Seat(Q)],
    );
    settle(&mut g);
    assert_eq!(g.object_view(last).zone, Hand);
}

#[test]
fn flesh_uses_last_graveyard_power_only_on_successful_exile() {
    let mut g = scenario(P);
    let donor = put(&mut g, Q, "Tarmogoyf", Graveyard);
    let recipient = put(&mut g, Q, "Hill Giant", Battlefield);
    paid_split(
        &mut g,
        FLESH,
        Left,
        [0, 0, 1, 0, 1, 3],
        &[Object(donor), Object(recipient)],
    );
    put(&mut g, P, "Forest", Graveyard);
    assert_eq!(stats(&g, donor).0, 2);
    let mut prevented = g.clone();
    with_prevented_zone_move(g.object_ref(donor), || settle(&mut prevented));
    assert_eq!(prevented.object_view(donor).zone, Graveyard);
    assert_eq!(stats(&prevented, recipient), (3, 3));
    let mut stale = g.clone();
    stale.move_object(recipient, Exile);
    stale.move_object(recipient, Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(donor).zone, Exile);
    assert_eq!(stats(&stale, recipient), (3, 3));
    settle(&mut g);
    assert_eq!(g.object_view(donor).zone, Exile);
    assert_eq!(g.counter_count(recipient, CounterKind::PlusOne), 2);
}

#[test]
fn blood_uses_the_creatures_lifelink_and_deathtouch_only_with_both_targets() {
    let mut g = scenario(Q);
    let source = put(&mut g, Q, "Vampire Nighthawk", Battlefield);
    let victim = put(&mut g, P, "Colossal Dreadmaw", Battlefield);
    let mut wrong = g.clone();
    let spell = put(&mut wrong, Q, FLESH, Hand);
    act(&mut wrong, split_action(spell, Right));
    reject(&mut wrong, target_card(victim));
    let mut same = g.clone();
    paid_split(
        &mut same,
        FLESH,
        Right,
        [0, 0, 0, 1, 1, 0],
        &[Object(source), Object(source)],
    );
    settle(&mut same);
    assert_eq!(same.object_view(source).zone, Graveyard);
    assert_eq!(same.state.players[1].life, 22);

    paid_split(
        &mut g,
        FLESH,
        Right,
        [0, 0, 0, 1, 1, 0],
        &[Object(source), Object(victim)],
    );
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(source), P);
    settle(&mut stolen);
    assert!(stolen.on_battlefield(victim));
    assert_eq!(stolen.object_view(victim).damage, 0);
    let mut missing = g.clone();
    missing.move_object(victim, Hand);
    settle(&mut missing);
    assert_eq!(missing.state.players[1].life, 20);
    g.add_counter(source, CounterKind::PlusOne, 1);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Graveyard);
    assert_eq!(g.state.players[1].life, 23);
}

#[test]
fn fused_blood_reads_power_after_flesh_and_still_resolves_without_the_donor() {
    let mut g = scenario(P);
    let donor = put(&mut g, P, "Serra Angel", Graveyard);
    let source = put(&mut g, P, "Grizzly Bears", Battlefield);
    put(&mut g, P, "Hardened Scales", Battlefield);
    paid_split(
        &mut g,
        FLESH,
        Both,
        [0, 0, 1, 1, 2, 3],
        &[Object(donor), Object(source), Object(source), Seat(Q)],
    );
    let mut stale = g.clone();
    stale.move_object(donor, Hand);
    settle(&mut stale);
    assert_eq!(stats(&stale, source), (2, 2));
    assert_eq!(stale.state.players[1].life, 18);
    settle(&mut g);
    assert_eq!(g.object_view(donor).zone, Exile);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 5);
    assert_eq!(g.state.players[1].life, 13);
}

#[test]
fn give_can_help_an_enemy_but_take_can_only_remove_your_creatures_plus_counters() {
    let mut g = scenario(Q);
    let ally = put(&mut g, Q, "Hill Giant", Battlefield);
    let enemy = put(&mut g, P, "Hill Giant", Battlefield);
    paid_split(&mut g, GIVE, Left, [0, 0, 0, 0, 1, 2], &[Object(enemy)]);
    settle(&mut g);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 3);
    let mut wrong = g.clone();
    let spell = put(&mut wrong, Q, GIVE, Hand);
    wrong.state.players[1].mana = [0, 1, 0, 0, 0, 2];
    act(&mut wrong, split_action(spell, Right));
    reject(&mut wrong, target_card(enemy));
    for count in [0, 2] {
        let mut take = g.clone();
        if count > 0 {
            take.add_counter(ally, CounterKind::PlusOne, count);
        }
        take.add_counter(ally, CounterKind::Stun, 1);
        paid_split(&mut take, GIVE, Right, [0, 1, 0, 0, 0, 2], &[Object(ally)]);
        settle(&mut take);
        assert_eq!(take.counter_count(ally, CounterKind::PlusOne), 0);
        assert_eq!(take.counter_count(ally, CounterKind::Stun), 1);
        assert_eq!(take.state.players[1].cards_drawn_this_turn, count);
        assert_eq!(take.hand_count(P), 0);
    }
}

#[test]
fn take_counts_preexisting_and_doubled_counters_unless_its_target_changes_sides() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Grizzly Bears", Battlefield);
    let foe = put(&mut g, Q, "Grizzly Bears", Battlefield);
    g.add_counter(ally, CounterKind::PlusOne, 1);
    put(&mut g, P, "Doubling Season", Battlefield);
    let mut different = g.clone();
    paid_split(
        &mut different,
        GIVE,
        Both,
        [0, 1, 0, 0, 1, 4],
        &[Object(foe), Object(ally)],
    );
    let mut stolen = different.clone();
    stolen.change_controller(stolen.object_ref(ally), Q);
    settle(&mut stolen);
    assert_eq!(stolen.counter_count(foe, CounterKind::PlusOne), 3);
    assert_eq!(stolen.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(stolen.hand_count(P), 0);
    settle(&mut different);
    assert_eq!(different.counter_count(foe, CounterKind::PlusOne), 3);
    assert_eq!(different.counter_count(ally, CounterKind::PlusOne), 0);
    assert_eq!(different.hand_count(P), 1);

    paid_split(
        &mut g,
        GIVE,
        Both,
        [0, 1, 0, 0, 1, 4],
        &[Object(ally), Object(ally)],
    );
    settle(&mut g);
    assert_eq!(stats(&g, ally), (2, 2));
    assert_eq!(g.hand_count(P), 7);
}
