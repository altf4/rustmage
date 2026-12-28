use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::{pass_pair, triggered};
use crate::flows::apply_raw_and_index;
const Q: Player = Player::P1;
#[test]
fn changeling_and_wither_apply_to_the_spells_themselves() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let b = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    let spell = put(&mut g, P, "Blades of Velis Vel", Zone::Hand);
    assert!(g.object_view(spell).card.has_subtype("Goblin"));
    announce(&mut g, spell, &[Target::Card(a), Target::Card(b)]);
    settle(&mut g);
    assert_eq!(stats(&g, a), (5, 3));
    assert_eq!(stats(&g, b), (7, 5));
    for id in [a, b] {
        assert!(g.has_subtype(id, "Cleric"));
        assert!(g.has_subtype(id, "Sliver"));
    }
    let s = put(&mut g, P, "Puncture Blast", Zone::Hand);
    cast(&mut g, s, Some(Target::Card(b)));
    settle(&mut g);
    assert_eq!(stats(&g, b), (4, 2));
    assert_eq!(g.object_view(b).damage, 0);
    assert_eq!(g.counter_count(b, CounterKind::MinusOne), 3);
    let s = put(&mut g, P, "Puncture Blast", Zone::Hand);
    cast(&mut g, s, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn opposing_discard_queues_damage_and_normal_casting_deals_two() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Guerrilla Tactics", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    let discard = put(&mut g, P, "Mind Rot", Zone::Hand);
    let card = put(&mut g, Q, "Guerrilla Tactics", Zone::Hand);
    let basic = put(&mut g, Q, "Swamp", Zone::Hand);
    put(&mut g, Q, "Island", Zone::Hand);
    cast(&mut g, discard, Some(Target::Player(Q)));
    pass_pair(&mut g);
    for id in [card, basic] {
        apply_raw_and_index(&mut g, Action::Discard { card: id });
    }
    triggered(&mut g, &[Target::Player(P)]);
    assert_eq!(g.state.players[0].life, 16);
}

#[test]
fn a_death_trigger_only_follows_the_exact_target_this_turn() {
    for blink in [true, false] {
        let mut g = scenario(P);
        let a = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let s = put(&mut g, P, "Otherworldly Outburst", Zone::Hand);
        cast(&mut g, s, Some(Target::Card(a)));
        settle(&mut g);
        assert_eq!(stats(&g, a), (4, 3));
        if blink {
            g.move_object(a, Zone::Exile);
            g.move_object(a, Zone::Battlefield);
        }
        let kill = put(&mut g, P, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(a)));
        settle(&mut g);
        let tokens = g.controlled_token_ids(P).collect::<Vec<_>>();
        assert_eq!(tokens.len(), usize::from(!blink));
        if !blink {
            assert_eq!(stats(&g, tokens[0]), (3, 2));
            assert!(g.has_subtype(tokens[0], "Eldrazi"));
            assert!(g.has_subtype(tokens[0], "Horror"));
        }
    }
}

#[test]
fn die_bands_create_the_right_token_count_and_type() {
    for (seed, n, subtype, pt) in [
        (7, 2, "Soldier", 1),
        (4, 2, "Knight", 2),
        (17, 3, "Knight", 2),
    ] {
        let mut g = scenario(P);
        let s = put(&mut g, P, "Recruitment Drive", Zone::Hand);
        cast(&mut g, s, None);
        g.state.rng.0 = seed;
        act(&mut g, Action::Pass);
        apply_raw_and_index(&mut g, Action::Pass);
        settle(&mut g);
        let tokens = g.controlled_token_ids(P).collect::<Vec<_>>();
        assert_eq!(tokens.len(), n);
        for id in tokens {
            assert!(g.has_subtype(id, subtype));
            assert_eq!(stats(&g, id), (pt, pt));
        }
    }
}
