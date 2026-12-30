pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(
            CREATURE_KIND | ENCHANTMENT_KIND,
        )),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
