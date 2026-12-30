pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::ZERO
            },
            TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
            &[Instruction::EXILE],
        )
    }],
    ..CardRules::EMPTY
};
