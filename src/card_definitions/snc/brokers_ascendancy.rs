pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::PutControlledPermanentCounterBatch {
            all: &[
                (
                    ControlledPermanentFilter {
                        all_kinds: CREATURE_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::PlusOne,
                    1,
                ),
                (
                    ControlledPermanentFilter {
                        all_kinds: PLANESWALKER_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::Loyalty,
                    1,
                ),
            ],
            other: &[],
        }],
    )],
    ..CardRules::EMPTY
};
