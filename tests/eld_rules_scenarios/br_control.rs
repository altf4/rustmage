//! Effects that depend on a live attacking cohort or the uninterrupted
//! presence of an exact source, and independent turn-long control changes.
use crate::eld::branch;
use crate::support::*;
use Player::{P0, P1};
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

#[test]
fn attacking_bonus_tracks_live_control_and_full_creature_types_in_both_layers() {
    const BONUS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledAttackersWithoutSubtype {
                subtype: "Human",
                keywords: Keywords::TRAMPLE,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BONUS)]);
    let mut g = scenario(P0);
    let provider = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    let [attacker, human, changeling, idle] = [
        "Grizzly Bears",
        "Knight of Grace",
        "Three Tree Mascot",
        "Bear Cub",
    ]
    .map(|name| put(&mut g, P0, name, Zone::Battlefield));
    let check = |g: &Game, expected: bool| {
        assert_eq!(stats(g, attacker), (if expected { 3 } else { 2 }, 2));
        assert_eq!(g.keywords(attacker).contains(Keywords::TRAMPLE), expected);
        for id in [human, changeling, idle] {
            assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
            assert_eq!(stats(g, id).0, 2);
        }
    };
    check(&g, false);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [attacker, human, changeling] {
        act(&mut g, Action::Attack { card });
    }
    branch(&mut g, Action::FinishAttackers);
    check(&g, true);
    let mut changed = g.clone();
    changed.record_control(changed.object_ref(provider), P1, None);
    check(&changed, false);
    let mut removed = g.clone();
    removed.move_object(provider, Zone::Graveyard);
    check(&removed, false);
    g.remove_from_combat(attacker, g.object_ref(attacker));
    check(&g, false);
}

const fn opponent(kinds: u16) -> TargetRule {
    TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds,
        relation: 1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}
const CAPTURE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &opponent(0),
                predicate: &TargetPredicate::Subtype("Human"),
            },
            opponent(16),
        ])),
        program: &[Instruction::GainControlWithoutAbilitiesOrCombatUntilSourceLeaves],
    }],
    ..CardRules::EMPTY
};
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
#[test]
fn a_captured_permanent_loses_abilities_and_combat_until_the_exact_source_leaves() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CAPTURE)]);
    let mut g = scenario(P0);
    let artifact = put(&mut g, P1, "Gingerbrute", Zone::Battlefield);
    let human = put(&mut g, P1, "Knight of Grace", Zone::Battlefield);
    let own = put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    let invalid = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    let source = put(&mut g, P0, "Hill Giant", Zone::Hand);
    cast(&mut g, source, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(&mut g, target(own));
    reject(&mut g, target(invalid));
    let mut steal_human = g.clone();
    branch(&mut steal_human, target(human));
    settle(&mut steal_human);
    assert_eq!(steal_human.object_view(human).controller, P0);
    assert!(!steal_human.keywords(human).contains(Keywords::FIRST_STRIKE));
    branch(&mut g, target(artifact));
    let mut before = g.clone();
    before.move_object(source, Zone::Graveyard);
    settle(&mut before);
    assert_eq!(before.object_view(artifact).controller, P1);
    let mut phased = g.clone();
    phased.phase_out_batch(&[source]);
    phased.phase_in_for_untap(P0);
    settle(&mut phased);
    assert_eq!(phased.object_view(artifact).controller, P1);
    settle(&mut g);
    let check = |g: &Game, active: bool| {
        assert_eq!(
            g.object_view(artifact).controller,
            if active { P0 } else { P1 }
        );
        assert_eq!(g.keywords(artifact).contains(Keywords::HASTE), !active);
        assert_eq!(g.combat_restricted(artifact, true), active);
        assert_eq!(g.combat_restricted(artifact, false), active);
    };
    check(&g, true);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: artifact,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let mut phased = g.clone();
    phased.phase_out_batch(&[source]);
    phased.phase_in_for_untap(P0);
    check(&phased, false);
    g.record_control(g.object_ref(source), P1, None);
    check(&g, true);
    g.move_object(source, Zone::Hand);
    check(&g, false);
}

#[test]
fn temporary_control_untaps_and_hastens_only_the_resolving_cohort() {
    const MASS: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::TakeCreaturesUntilEndTurn]),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &MASS)]);
    let mut g = scenario(P1);
    let own = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    for id in [own, enemy] {
        g.state.objects[id as usize].tapped = true;
    }
    let spell = put(&mut g, P1, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    for id in [own, enemy] {
        let view = g.object_view(id);
        assert_eq!(view.controller, P1);
        assert!(!view.tapped);
        assert!(view.keywords.contains(Keywords::HASTE));
    }
    let late = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    assert_eq!(g.object_view(late).controller, P0);
    g.begin_step(Step::End);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(own).controller, P1);
    assert_eq!(g.object_view(enemy).controller, P0);
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
}
