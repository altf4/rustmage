pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CounterAndDamageController(2)],
    ),
    ..CardRules::EMPTY
};
