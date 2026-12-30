pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(3), Instruction::discard(1)],
    ),
    ..CardRules::EMPTY
};
