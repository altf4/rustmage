pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(1),
            Instruction::investigate(Card(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
