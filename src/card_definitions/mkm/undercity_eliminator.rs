pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_pay(
                &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT_OR_CREATURE),
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                1,
            ),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::EXILE],
        },
    ],
    ..CardRules::EMPTY
};
