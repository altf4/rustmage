pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE],
    )],
    ..CardRules::EMPTY
};
