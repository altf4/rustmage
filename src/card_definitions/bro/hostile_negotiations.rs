pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopInTwoPiles(3),
            Instruction::lose_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
