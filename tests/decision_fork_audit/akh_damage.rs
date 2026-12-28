//! A damage replacement followed by a decision about the resulting counters.

use super::*;

const DAMAGE_TO_COUNTERS: ReplacementSpec =
    ReplacementSpec::ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters;
const DAMAGE_DOUBLE: ReplacementSpec = ReplacementSpec::MultiplyControlledDamage(2);
const COUNTER_DOUBLE: ReplacementSpec = ReplacementSpec::Counters {
    filter: ReplacementFilter::Permanent,
    kind: None,
    factor: 2,
    add: 0,
    effects_only: true,
};
const COUNTER_HALF: ReplacementSpec = ReplacementSpec::HalveCountersPlacedByOpponents;

macro_rules! opener_with_replacement {
    ($spec:expr) => {
        CardRules {
            static_groups: &[StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::Replacement(0, $spec)],
            }],
            extras: &CardExtras {
                opening_hand_battlefield: true,
                replacement_effects: &[$spec],
                ..CardExtras::EMPTY
            },
            ..opener(2, 10)
        }
    };
}

#[test]
fn akh_damage_replacement_continues_through_counter_replacement() {
    const MAGE: CardRules = opener_with_replacement!(DAMAGE_TO_COUNTERS);
    const DAMAGE: CardRules = opener_with_replacement!(DAMAGE_DOUBLE);
    const DOUBLE: CardRules = opener_with_replacement!(COUNTER_DOUBLE);
    const HALF: CardRules = opener_with_replacement!(COUNTER_HALF);
    const RECIPIENT: CardRules = opener(2, 10);

    let mut audit = Audit::default();
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Shock"])
        .other(&[
            "Gigantosaurus",
            "Doubling Season",
            "Vorinclex, Monstrous Raider",
        ])
        .rules("Grizzly Bears", &MAGE)
        .rules("Bear Cub", &DAMAGE)
        .rules("Gigantosaurus", &RECIPIENT)
        .rules("Doubling Season", &DOUBLE)
        .rules("Vorinclex, Monstrous Raider", &HALF)
        .start(&mut audit);

    let recipient = t.id("Gigantosaurus");
    t.cast("Shock", Some(Target::Card(recipient)));
    t.pass();
    assert_eq!(t.kind(), K::Replacement);
    assert_eq!(t.game().actor(), Some(P1));
    let initial = t.game().observe(P1).replacement_choice.unwrap();
    assert_eq!(initial.kind, "Damage");
    assert_eq!(initial.effects.len(), 2);
    let doubler = t.game().object_ref(t.id("Bear Cub"));
    t.act(Action::ChooseReplacement {
        source: doubler,
        ability: 0,
    });

    assert_eq!(t.kind(), K::Replacement);
    let counters = t.game().observe(P1).replacement_choice.unwrap();
    assert_eq!(counters.kind, "Counters");
    assert_eq!(counters.object, Some(t.game().object_ref(recipient)));
    assert_eq!(counters.counters.unwrap().minus_one, 4);
    assert_eq!(t.game().counter_count(recipient, CounterKind::MinusOne), 0);
    let doubler = t.game().object_ref(t.id("Doubling Season"));
    t.act(Action::ChooseReplacement {
        source: doubler,
        ability: 0,
    });

    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().counter_count(recipient, CounterKind::MinusOne), 4);
    assert_eq!(t.game().object_view(recipient).damage, 0);
    drop(t);
    audit.check(&[K::Replacement]);
}
