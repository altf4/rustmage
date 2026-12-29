pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(INSTANT_KIND)),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
