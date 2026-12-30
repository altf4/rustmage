pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::gain_life(2),
            Instruction::may_discard(2, 1),
            Instruction::draw(3),
        ],
    ),
    ..CardRules::EMPTY
};
