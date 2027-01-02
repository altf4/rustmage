pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        TargetPlan::Random(TargetRule::Any),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
