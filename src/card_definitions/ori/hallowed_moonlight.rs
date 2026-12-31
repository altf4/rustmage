pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileUncastCreatureEntriesUntilCleanup,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
