pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_pay(
            &[ResolutionCost {
                objects: Some(ResolutionObjectCost {
                    cost: AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE),
                    count: 1,
                }),
                ..ResolutionCost::FREE
            }],
            1,
        ),
        Instruction::grow(Subject::Source, 2, 2),
    ])],
    ..CardRules::EMPTY
};
