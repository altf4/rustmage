pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5331), 1),
            Instruction::surveil(2),
        ],
    ),
    ..CardRules::EMPTY
};
