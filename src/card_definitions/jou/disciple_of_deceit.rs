pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[
            Instruction::may_pay(
                &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            filter: SacrificeFilter {
                                nonland: true,
                                ..SacrificeFilter::ANY
                            },
                            ..AdditionalCost::DISCARD
                        },
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                1,
            ),
            Instruction::SearchExactManaValueToHand(AmountValue::PaidDiscardManaValue),
        ],
    )],
    ..CardRules::EMPTY
};
