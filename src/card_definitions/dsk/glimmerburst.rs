pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::create_tokens(Card(5294), 1),
        ],
    ),
    ..CardRules::EMPTY
};
