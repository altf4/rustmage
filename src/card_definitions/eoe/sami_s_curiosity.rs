pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::gain_life(2),
            Instruction::create_tokens(Card(5238), 1),
        ],
    ),
    ..CardRules::EMPTY
};
