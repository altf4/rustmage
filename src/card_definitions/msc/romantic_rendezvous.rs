pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::discard(1), Instruction::draw(2)],
    ),
    ..CardRules::EMPTY
};
