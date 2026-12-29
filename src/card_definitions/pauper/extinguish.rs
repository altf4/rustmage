pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(SORCERY_KIND)),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
