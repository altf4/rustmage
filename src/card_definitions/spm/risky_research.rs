pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::surveil(2),
            Instruction::draw(2),
            Instruction::lose_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
