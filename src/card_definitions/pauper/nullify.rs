pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTypes {
            kinds: 1,
            subtypes: &["Aura"],
            excluded_subtypes: &[],
            targets_controlled_permanent: false,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
