pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::OpponentExilesNonlandFromTop(6),
            Instruction::OpponentCastsRememberedExileFree,
        ],
    ),
    ..CardRules::EMPTY
};
