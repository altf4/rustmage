pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::double_power(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};
