pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[TargetRule::SPELL, TargetRule::ABILITY])),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
