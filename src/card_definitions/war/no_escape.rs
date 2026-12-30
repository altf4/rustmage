pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND | PLANESWALKER_KIND)),
        &[Instruction::CounterExile, Instruction::scry(1)],
    ),
    ..CardRules::EMPTY
};
