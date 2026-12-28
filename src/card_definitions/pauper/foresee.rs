pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::scry(4), Instruction::draw(2)],
    ),
    ..CardRules::EMPTY
};
