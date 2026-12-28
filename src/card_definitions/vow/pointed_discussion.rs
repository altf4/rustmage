pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::lose_life(2),
            Instruction::create_tokens(Card::from_catalogue_id(5346), 1),
        ],
    ),
    ..CardRules::EMPTY
};
