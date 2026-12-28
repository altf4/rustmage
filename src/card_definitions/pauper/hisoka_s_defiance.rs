pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTypes {
            kinds: 0,
            subtypes: &["Spirit", "Arcane"],
            excluded_subtypes: &[],
            targets_controlled_permanent: false,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
