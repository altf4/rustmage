pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE],
    )],
    ..CardRules::EMPTY
};
