pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTypes {
            kinds: 8,
            subtypes: &["Aura"],
            excluded_subtypes: &[],
            targets_controlled_permanent: true,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
