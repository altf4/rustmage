pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::OPPOSING_CREATURE),
        &[Instruction::RETURN_TO_HAND, Instruction::scry(1)],
    ),
    ..CardRules::EMPTY
};
