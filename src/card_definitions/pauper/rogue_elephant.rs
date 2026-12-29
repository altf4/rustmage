pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayPayCosts {
            costs: &[ResolutionCost {
                objects: Some(ResolutionObjectCost {
                    cost: AdditionalCost::sacrifice(SacrificeFilter {
                        subtype: Some("Forest"),
                        ..SacrificeFilter::LAND
                    }),
                    count: 1,
                }),
                ..ResolutionCost::FREE
            }],
            skip: 1,
        },
        Instruction::Skip(1),
        Instruction::SacrificeSource,
    ])],
    ..CardRules::EMPTY
};
