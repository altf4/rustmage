pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[Instruction::damage(1), Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
