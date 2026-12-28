pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::OwnedCreature),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::sacrifice(SacrificeFilter {
                            source_only: true,
                            ..SacrificeFilter::ANY
                        }),
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL),
        ],
    }],
    ..CardRules::EMPTY
};
