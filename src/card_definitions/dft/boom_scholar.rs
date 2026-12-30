// The discount excludes this exact permanent; the grant freezes a deduplicated union.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OtherControlledExhaustGenericReduction(2)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::Red, ChoiceColor::Green],
            )),
            &[
                Instruction::grant_group(
                    BattlefieldGroup::Matching(&[
                        BattlefieldFilter::YOUR_CREATURE,
                        BattlefieldFilter {
                            subtype: Some("Vehicle"),
                            ..BattlefieldFilter::YOURS
                        },
                    ]),
                    Keywords::TRAMPLE,
                ),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            ],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
