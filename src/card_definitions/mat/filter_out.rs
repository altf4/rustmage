pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnPermanentsWithoutKinds(1 | 2)],
    ),
    ..CardRules::EMPTY
};
