pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::gain_life(3)]),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::PutControlledPermanentCounterBatch {
                all: &[(
                    ControlledPermanentFilter {
                        all_kinds: CREATURE_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::PlusOne,
                    1,
                )],
                other: &[(
                    ControlledPermanentFilter {
                        all_kinds: PLANESWALKER_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::Loyalty,
                    1,
                )],
            }],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::YOURS,
            Keywords::VIGILANCE,
        ))],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
