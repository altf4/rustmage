pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND | ENCHANTMENT_KIND)),
        &[Instruction::CounterExile],
    ),
    ..CardRules::EMPTY
};
