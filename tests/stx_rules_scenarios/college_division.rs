//! Independently declared target groups, including an overlapping object.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DIVIDED: TargetSpec = TargetSpec {
    rule: TargetRule::Any,
    min: 0,
    max: 4,
};
const TWO_PERMANENTS: TargetSpec = TargetSpec {
    rule: TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 0,
        relation: -1,
        nonland: false,
        other: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    min: 2,
    max: 2,
};
const DAMAGE_FIRST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[DIVIDED, TWO_PERMANENTS]),
        &[
            Instruction::DamageDivided {
                total: AmountValue::Fixed(4),
                remember_creatures: false,
            },
            Instruction::SelectGroup(1),
            Instruction::Tap,
        ],
    ),
    ..CardRules::EMPTY
};
const DAMAGE_SECOND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TWO_PERMANENTS, DIVIDED]),
        &[
            Instruction::Tap,
            Instruction::SelectGroup(1),
            Instruction::DamageDivided {
                total: AmountValue::Fixed(4),
                remember_creatures: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn pick(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
}

#[test]
fn empty_division_never_allocates_to_a_required_tap_target() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Abrade").unwrap(), &DAMAGE_FIRST)]);
    let mut g = scenario(Player::P0);
    let spell = put(&mut g, Player::P0, "Abrade", Zone::Hand);
    let left = put(&mut g, Player::P1, "Hill Giant", Zone::Battlefield);
    let right = put(&mut g, Player::P1, "Forest", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::FinishTargets);
    reject(&mut g, Action::FinishTargets);
    pick(&mut g, Target::Card(left));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(left),
        },
    );
    pick(&mut g, Target::Card(right));
    pay(&mut g);
    assert!(g.state.stack.last().unwrap().target_allocations.is_none());
    settle(&mut g);
    assert!(g.object_view(left).tapped && g.object_view(right).tapped);
    assert_eq!(g.object_view(left).damage, 0);
}

#[test]
fn copied_division_retains_its_two_shares_when_either_occurrence_is_retargeted() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Abrade").unwrap(), &DAMAGE_SECOND),
        (Card::from_name("Opt").unwrap(), &COPY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let original = put(&mut g, p, "Abrade", Zone::Hand);
    let copy = put(&mut g, p, "Opt", Zone::Hand);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    g.add_counter(giant, CounterKind::PlusOne, 6);
    act(&mut g, Action::AnnounceCast { card: original });
    pick(&mut g, Target::Card(giant));
    pick(&mut g, Target::Card(land));
    pick(&mut g, Target::Card(giant));
    pick(&mut g, Target::Player(p.other()));
    act(&mut g, Action::FinishTargets);
    reject(&mut g, Action::AllocateTargetAmount { amount: 4 });
    act(&mut g, Action::AllocateTargetAmount { amount: 3 });
    act(&mut g, Action::AllocateTargetAmount { amount: 1 });
    pay(&mut g);
    let shares = g
        .state
        .stack
        .last()
        .unwrap()
        .target_allocations
        .as_ref()
        .unwrap();
    assert_eq!(shares.len(), 2);
    assert!(shares.iter().all(|row| row.target.group == 1));
    cast(&mut g, copy, Some(Target::Spell(original)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let checkpoint = g.snapshot();
    let mut unchanged = g.clone();
    let mut small_share = g.clone();
    let original_targets = g.observe(p).retarget.unwrap().original;
    let occurrence = |group, target| {
        original_targets
            .iter()
            .position(|b| b.group == group && b.target == target)
            .unwrap() as u32
    };
    let change = Action::SetStackTarget {
        index: occurrence(0, Target::Card(giant)),
        target: Target::Card(other),
    };
    let index = g.legal_actions().iter().position(|a| *a == change).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, g.revision(), index).unwrap();
    act(&mut g, change);
    assert_eq!(g.snapshot(), indexed.snapshot());
    act(
        &mut g,
        Action::SetStackTarget {
            index: occurrence(1, Target::Card(giant)),
            target: Target::Player(p),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 17);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.object_view(giant).damage, 3);
    assert!(g.object_view(other).tapped);
    // The unchanged large share follows the creature even when the original
    // player slot, which sorts first on the stack, is assigned elsewhere.
    let player_slot = occurrence(1, Target::Player(p.other()));
    act(
        &mut small_share,
        Action::SetStackTarget {
            index: player_slot,
            target: Target::Player(p),
        },
    );
    act(
        &mut small_share,
        Action::RestoreStackTarget { index: player_slot },
    );
    act(
        &mut small_share,
        Action::SetStackTarget {
            index: player_slot,
            target: Target::Player(p),
        },
    );
    act(&mut small_share, Action::FinishStackTargets);
    settle(&mut small_share);
    assert_eq!(small_share.state.players[p.index()].life, 19);
    assert_eq!(small_share.state.players[p.other().index()].life, 19);
    assert_eq!(small_share.object_view(giant).damage, 6);

    unchanged.restore(&checkpoint).unwrap();
    act(&mut unchanged, Action::FinishStackTargets);
    settle(&mut unchanged);
    assert_eq!(unchanged.state.players[p.index()].life, 20);
    assert_eq!(unchanged.state.players[p.other().index()].life, 18);
    assert_eq!(unchanged.object_view(giant).damage, 6);
    assert!(!unchanged.object_view(other).tapped);
}
