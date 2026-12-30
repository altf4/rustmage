pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(1), Instruction::Learn],
    ),
    ..CardRules::EMPTY
};
