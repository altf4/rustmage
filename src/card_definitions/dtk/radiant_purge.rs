pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::permanent(CREATURE_KIND | ENCHANTMENT_KIND, TargetRelation::Any),
                predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(0)),
            },
            predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(1)),
        }),
        &[Instruction::EXILE],
    ),
    ..CardRules::EMPTY
};
