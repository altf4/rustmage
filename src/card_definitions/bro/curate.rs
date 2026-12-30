pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::surveil(2), Instruction::draw(1)],
    ),

    ..CardRules::EMPTY
};
