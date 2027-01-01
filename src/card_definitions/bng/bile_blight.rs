pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrowTargetCreatureNameGroup(-3, -3)],
    ),
    ..CardRules::EMPTY
};
