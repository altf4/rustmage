pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter {
                    kinds: ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::Bolster(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
