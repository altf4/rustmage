pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(1 | PLANESWALKER_KIND)),
        &[Instruction::CounterExile, Instruction::scry(1)],
    ),
    ..CardRules::EMPTY
};
