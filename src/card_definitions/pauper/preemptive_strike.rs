pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SpellKinds {
            kinds: 1,
            excluded: 0,
        })),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
