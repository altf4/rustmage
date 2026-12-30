pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTypes {
            kinds: INSTANT_KIND,
            subtypes: &["Aura"],
            excluded_subtypes: &[],
            targets_controlled_permanent: true,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
