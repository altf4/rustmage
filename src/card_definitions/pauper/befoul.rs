pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            object(2),
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::WithoutColors(4),
            },
        ])),
        &[Instruction::DestroyWithoutRegeneration],
    ),
    ..CardRules::EMPTY
};
