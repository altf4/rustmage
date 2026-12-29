pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ReturnDeath(ReturnDeathFilter::OwnedCreature),
        &[
            Instruction::may_pay(
                &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::sacrifice(SacrificeFilter::SOURCE),
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                1,
            ),
            Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL),
        ],
    )],
    ..CardRules::EMPTY
};
