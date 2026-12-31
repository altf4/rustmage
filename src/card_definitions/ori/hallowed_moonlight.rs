pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileUncastCreatureEntriesIncludingTokensUntilCleanup,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
