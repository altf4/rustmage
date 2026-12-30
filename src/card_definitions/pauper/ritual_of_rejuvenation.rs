pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::gain_life(4), Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
