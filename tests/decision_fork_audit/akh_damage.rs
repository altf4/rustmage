//! A damage replacement followed by a decision about the resulting counters.

use super::*;

const DAMAGE_TO_COUNTERS: ReplacementSpec =
    ReplacementSpec::ReplaceControlledNoncombatDamageToOpposingCreaturesWithCounters;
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
    const DAMAGE: CardRules = spell(&[
        Instruction::DamageCannotBePreventedThisTurn,
        Instruction::DoubleControlledDamageThisTurn,
    ]);
    const DOUBLE: CardRules = opener_with_replacement!(COUNTER_DOUBLE);
    const HALF: CardRules = opener_with_replacement!(COUNTER_HALF);
    const RECIPIENT: CardRules = opener(2, 10);

    let mut audit = Audit::default();
    let mut t = Deal::new(&["Grizzly Bears", "Opt", "Shock"])
        .other(&[
            "Gigantosaurus",
            "Doubling Season",
            "Vorinclex, Monstrous Raider",
        ])
        .rules("Grizzly Bears", &MAGE)
        .rules("Opt", &DAMAGE)
        .rules("Gigantosaurus", &RECIPIENT)
        .rules("Doubling Season", &DOUBLE)
        .rules("Vorinclex, Monstrous Raider", &HALF)
        .start(&mut audit);

    let recipient = t.id("Gigantosaurus");
    t.resolve("Opt");
    t.cast("Shock", Some(Target::Card(recipient)));
    t.pass();
    assert_eq!(t.kind(), K::Replacement);
    assert_eq!(t.game().actor(), Some(P1));
    let initial = t.game().observe(P1).replacement_choice.unwrap();
    assert_eq!(initial.kind, "Damage");
    assert_eq!(initial.effects.len(), 1);
    assert_eq!(initial.controlled_damage_doublers.len(), 1);
    t.act(Action::ChooseResolvedDamageReplacement {
        effect: initial.controlled_damage_doublers[0].id,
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

#[test]
fn akh_negative_entry_counters_keep_the_entrant_through_replacement_choice() {
    const REDUCE: ReplacementSpec =
        ReplacementSpec::ReduceControlledCreatureMinusOneCounterPlacement;
    const VIZIER: CardRules = opener_with_replacement!(REDUCE);
    const DOUBLE: CardRules = opener_with_replacement!(COUNTER_DOUBLE);
    const ENTRANT: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        enters: InitialCounters {
            minus_one: 1,
            plus_one: 0,
            loyalty: 0,
            stun: 0,
            lore: 0,
        },
        ..CardRules::EMPTY
    };

    let mut audit = Audit::default();
    let mut t = Deal::new(&["Grizzly Bears", "Doubling Season", "Hill Giant"])
        .rules("Grizzly Bears", &VIZIER)
        .rules("Doubling Season", &DOUBLE)
        .rules("Hill Giant", &ENTRANT)
        .start(&mut audit);

    let entrant = t.id("Hill Giant");
    t.cast("Hill Giant", None);
    t.pass();
    assert_eq!(t.kind(), K::Replacement);
    assert_eq!(t.game().actor(), Some(P0));
    let initial = t.game().observe(P0).replacement_choice.unwrap();
    assert_eq!(initial.object.unwrap().card, entrant);
    assert_eq!(initial.counters.unwrap().minus_one, 1);
    assert_eq!(initial.effects.len(), 2);
    let reducer = t.game().object_ref(t.id("Grizzly Bears"));
    t.act(Action::ChooseReplacement {
        source: reducer,
        ability: 0,
    });

    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(t.game().counter_count(entrant, CounterKind::MinusOne), 0);
    drop(t);
    audit.check(&[K::Replacement]);
}
