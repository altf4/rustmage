//! Timing of attack, draw, untap and library-size checks.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OTHER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledCreatureAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Entering, 0, 1)],
    }],
    ..CardRules::EMPTY
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(
                PlayerSet::ControllingCreaturePowerAtLeast(4),
                AmountValue::Fixed(1),
            ),
            Instruction::DestroyCreaturesWithoutKinds(0),
        ],
    ),
    ..CardRules::EMPTY
};
const CONDITIONAL: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(
            UntapRestriction::ControllerStepIf(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Bear"),
                basic: false,
                other: false,
                cards_only: false,
            })),
        )],
    }],
    ..CardRules::EMPTY
};
const FREEZE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::ControlledBy {
                players: PlayerSet::Targeted,
                kinds: 0,
            },
            predicates: &[TargetPredicate::WithoutKinds(2)],
            effect: BattlefieldGroupEffect::TapAndSkipNextUntap,
        }],
    ),
    ..CardRules::EMPTY
};
const LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::CONTROLLER_LANDS)),
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::RememberedCount),
                destination: LibraryPickDestination::Top,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::WinIfLibraryAtMostRememberedCount,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn other_attacker_events_exclude_the_source_and_follow_only_the_original_attacker() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OTHER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let observer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [observer, attacker] {
        act(&mut g, Action::Attack { card });
    }
    branch(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    let mut after_blink = g.clone();
    after_blink.move_object(attacker, Zone::Exile);
    after_blink.move_object(attacker, Zone::Battlefield);
    settle(&mut after_blink);
    assert_eq!(stats(&after_blink, attacker), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (2, 3));
    assert_eq!(stats(&g, observer), (3, 3));
}

#[test]
fn draw_once_per_qualifying_player_before_destruction_uses_effective_power() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &SWEEP)]);
    let p = Player::P1;
    for qualify in [false, true] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        if qualify {
            g.add_counter(bear, CounterKind::PlusOne, 2);
        }
        for _ in 0..2 {
            put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
        }
        cast(&mut g, spell, None);
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if qualify { 1 } else { 0 }
        );
        assert_eq!(g.state.players[p.other().index()].cards_drawn_this_turn, 1);
        assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    }
}

#[test]
fn conditional_untap_checks_live_control_and_only_affects_the_step() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CONDITIONAL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let sleeper = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.tap_objects(&[sleeper]);
    assert!(!g.untap_active_player());
    assert!(g.object_view(sleeper).tapped);
    g.untap_objects(&[sleeper], untap_rules::UntapCause::Effect);
    assert!(!g.object_view(sleeper).tapped);
    g.tap_objects(&[sleeper]);
    g.change_controller(g.object_ref(bear), p.other());
    assert!(!g.untap_active_player());
    assert!(!g.object_view(sleeper).tapped);
}

#[test]
fn group_freeze_follows_the_exact_nonlands_including_tapped_ones_but_excludes_later_entries() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &FREEZE)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, q, "Island", Zone::Battlefield);
    let first = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
    let third = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    g.tap_objects(&[second]);
    g.grant_keyword_effects(&[first], g.object_ref(first), Keywords::HEXPROOF);
    cast(&mut g, spell, Some(Target::Player(q)));
    settle(&mut g);
    assert!(!g.object_view(land).tapped && !g.object_view(own).tapped);
    for id in [first, second, third] {
        assert!(g.object_view(id).tapped);
    }
    let late = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    g.move_object(third, Zone::Exile);
    g.move_object(third, Zone::Battlefield);
    g.tap_objects(&[third, late]);
    g.change_controller(g.object_ref(first), p);
    assert!(!g.untap_active_player());
    assert!(g.object_view(first).tapped);
    assert!(!g.untap_active_player());
    assert!(!g.object_view(first).tapped);
    g.state.active = q;
    assert!(!g.untap_active_player());
    assert!(g.object_view(second).tapped);
    assert!(!g.object_view(third).tapped && !g.object_view(late).tapped);
    assert!(!g.untap_active_player());
    assert!(!g.object_view(second).tapped);
}

#[test]
fn private_selection_compares_the_full_saved_amount_to_library_size_including_zero() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &LOOK)]);
    let p = Player::P0;
    for (amount, size, win) in [
        (0, 0, true),
        (0, 8, false),
        (7, 8, false),
        (8, 8, true),
        (9, 8, true),
    ] {
        let mut g = scenario(p);
        if size == 0 {
            for card in g.state.players[p.index()].library.clone() {
                g.move_object(card, Zone::Graveyard);
            }
        }
        for _ in 0..amount {
            put(&mut g, p, "Island", Zone::Battlefield);
        }
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        if amount > 0 {
            assert_eq!(
                g.observe(p).library_selection.unwrap().remaining.len(),
                amount.min(size)
            );
            assert!(g.observe(p.other()).library_selection.is_none());
            reject(&mut g, Action::SelectLibrary { card: spell });
            branch(&mut g, Action::FinishLibrarySelection);
        }
        assert_eq!(g.outcome(), win.then_some(Outcome::Winner(p)));
    }
}
