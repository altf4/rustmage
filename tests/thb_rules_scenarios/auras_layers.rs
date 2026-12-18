//! Active layers and exact grantors for Auras.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const AURA: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
const TASKS: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AURA),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            },
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveGrantorCounterThenDestroyIfEmpty(
            CounterKind::Task,
        )],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Task, 4)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn granted(g: &Game, id: CardId) -> Action {
    Action::AnnounceAttachedAbility {
        grantor: g.object_ref(id),
        ability: 0,
    }
}

#[test]
fn tap_ability_survives_its_own_removal_effect_and_only_the_latest_grant_applies() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &TASKS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p.other(), "Healer's Hawk", Zone::Battlefield);
    let [first, last] = [0, 1].map(|_| {
        let aura = put(&mut g, p, "Pacifism", Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(creature)));
        settle(&mut g);
        assert_eq!(g.counter_count(aura, CounterKind::Task), 4);
        aura
    });
    assert!(!g.keywords(creature).contains(Keywords::FLYING));
    let earlier = granted(&g, first);
    let later = granted(&g, last);
    reject(&mut g, later.clone());
    g.state.priority = p.other();
    reject(&mut g, earlier.clone());
    branch(&mut g, later);
    pay(&mut g);
    assert!(g.object_view(creature).tapped);
    assert_eq!(g.counter_count(last, CounterKind::Task), 4);
    let mut remaining = g.clone();
    settle(&mut remaining);
    assert_eq!(remaining.counter_count(last, CounterKind::Task), 3);
    assert_eq!(remaining.counter_count(first, CounterKind::Task), 4);

    let mut stale = g.clone();
    stale.move_object(last, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.counter_count(first, CounterKind::Task), 4);
    for count in [0, 1] {
        let mut child = g.clone();
        child.pay_counters(last, &Counters::of(CounterKind::Task, 4 - count));
        settle(&mut child);
        assert_eq!(child.object_view(last).zone, Zone::Graveyard);
        assert_eq!(child.counter_count(first, CounterKind::Task), 4);
        assert!(!child.keywords(creature).contains(Keywords::FLYING));
        child.move_object(first, Zone::Hand);
        assert!(child.keywords(creature).contains(Keywords::FLYING));
    }
}
