use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};
use crate::{next_turn, passes, support::*};
use rustmage_core::{cards::*, engine::*};

const VADROK: &str = "Mythos of Vadrok";

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn assign(amount: u64) -> Action {
    Action::AllocateTargetAmount { amount }
}

#[test]
fn vadrok_accepts_zero_through_five_distinct_recipients_and_only_positive_shares() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, VADROK, Zone::Hand);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let bears: Vec<_> = (0..6)
        .map(|i| {
            put(
                &mut g,
                if i % 2 == 0 { p } else { p.other() },
                "Grizzly Bears",
                Zone::Battlefield,
            )
        })
        .collect();
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    reject(&mut g, target(land));
    reject(&mut g, target(artifact));
    let mut empty = g.clone();
    act(&mut empty, Action::FinishTargets);
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.object_view(spell).zone, Zone::Graveyard);
    assert!(bears.iter().all(|&id| empty.object_view(id).damage == 0));

    act(&mut g, target(bears[3]));
    reject(&mut g, target(bears[3]));
    let mut single = g.clone();
    act(&mut single, Action::FinishTargets);
    reject(&mut single, assign(4));
    act(&mut single, assign(5));
    pay(&mut single);
    settle(&mut single);
    assert_eq!(single.object_view(bears[3]).zone, Zone::Graveyard);

    for &id in &[bears[0], bears[1], bears[2], bears[4]] {
        act(&mut g, target(id));
    }
    reject(&mut g, target(bears[5]));
    reject(&mut g, assign(0));
    reject(&mut g, assign(2));
    for _ in 0..5 {
        act(&mut g, assign(1));
    }
    pay(&mut g);
    settle(&mut g);
    assert!(bears[..5].iter().all(|&id| g.object_view(id).damage == 1));
    assert_eq!(g.object_view(bears[5]).damage, 0);
}

#[test]
fn vadrok_checks_both_colors_and_restricts_every_legal_target_even_if_damage_was_prevented() {
    let p = Player::P0;
    for (mana, locked) in [
        ([0, 0, 0, 2, 0, 2], false),
        ([1, 0, 0, 2, 0, 1], false),
        ([0, 1, 0, 2, 0, 1], false),
        ([1, 1, 0, 2, 0, 0], true),
    ] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, VADROK, Zone::Hand);
        let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let spare = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let elf = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
        g.add_counter(elf, CounterKind::Shield, 1);
        let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 4);
        let serpent = put(&mut g, p.other(), "Lava Serpent", Zone::Battlefield);
        g.state.players[0].mana = mana;
        act(&mut g, Action::AnnounceCast { card: spell });
        choose_targets(
            &mut g,
            &[
                Target::Card(serpent),
                Target::Card(elf),
                Target::Card(walker),
            ],
        );
        reject(&mut g, assign(4));
        apply_raw_and_index(&mut g, assign(2));
        act(&mut g, assign(1));
        reject(&mut g, assign(1));
        act(&mut g, assign(2));
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(g.object_view(serpent).damage, 2);
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 2);
        assert_eq!(g.counter_count(elf, CounterKind::Shield), 0);
        assert_eq!(g.object_view(elf).zone, Zone::Battlefield);
        assert_eq!(g.object_view(elf).damage, 0);

        let mut blocks = g.clone();
        attack(&mut blocks, attacker);
        advance(&mut blocks, |g| g.state.pending == Pending::Blockers);
        for blocker in [elf, serpent, spare] {
            assert_eq!(
                blocks
                    .legal_actions()
                    .contains(&Action::Block { attacker, blocker }),
                !locked || blocker == spare
            );
        }

        next_turn(&mut g);
        advance(&mut g, |g| g.state.step == Step::Main1);
        let tap = Action::TapMana { card: elf };
        let loyalty = Action::AnnounceActivate {
            card: walker,
            ability: 0,
            counter_payment: Counters::default(),
        };
        assert_eq!(g.legal_actions().contains(&tap), !locked);
        assert_eq!(g.legal_actions().contains(&loyalty), !locked);
        let mut combat = g.clone();
        advance(&mut combat, |g| g.state.pending == Pending::Attackers);
        for card in [elf, serpent, spare] {
            assert_eq!(
                combat.legal_actions().contains(&Action::Attack { card }),
                !locked || card == spare
            );
        }
        next_turn(&mut g);
        act(&mut g, Action::Pass);
        act(&mut g, tap);
        assert!(g.object_view(elf).tapped);
    }
}

#[test]
fn vadrok_never_redistributes_a_lost_share_or_restricts_an_illegal_target() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, VADROK, Zone::Hand);
    let first = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let last = put(&mut g, p.other(), "Lava Serpent", Zone::Battlefield);
    g.state.players[0].mana = [1, 1, 0, 2, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    choose_targets(&mut g, &[Target::Card(first), Target::Card(last)]);
    act(&mut g, assign(3));
    act(&mut g, assign(2));
    pay(&mut g);
    g.add_counter(first, CounterKind::Hexproof, 1);
    settle(&mut g);
    assert_eq!(g.object_view(last).damage, 2);
    assert_eq!(g.object_view(first).damage, 0);
    act(&mut g, Action::Pass);
    act(&mut g, Action::TapMana { card: first });
}

#[test]
fn vadrok_copy_preserves_the_split_when_retargeted_but_inherits_no_mana_payment() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Double Vision", Zone::Battlefield);
    let spell = put(&mut g, p, VADROK, Zone::Hand);
    let original = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let alternate = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let shared = put(&mut g, p.other(), "Lava Serpent", Zone::Battlefield);
    for id in [original, alternate] {
        g.add_counter(id, CounterKind::PlusOne, 4);
    }
    g.state.players[0].mana = [1, 1, 0, 2, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    choose_targets(&mut g, &[Target::Card(shared), Target::Card(original)]);
    act(&mut g, assign(2));
    act(&mut g, assign(3));
    pay(&mut g);
    passes(&mut g);
    let copy = g.observe(p).retarget.unwrap();
    assert!(copy.item.is_copy);
    let index = copy
        .original
        .iter()
        .position(|row| row.target == Target::Card(original))
        .unwrap() as u32;
    act(
        &mut g,
        Action::SetStackTarget {
            index,
            target: Target::Card(alternate),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.object_view(shared).damage, 4);
    assert_eq!(g.object_view(original).damage, 3);
    assert_eq!(g.object_view(alternate).damage, 3);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::TapMana { card: original });
    act(&mut g, Action::TapMana { card: alternate });
}
