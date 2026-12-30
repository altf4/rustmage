pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5342), 2),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
