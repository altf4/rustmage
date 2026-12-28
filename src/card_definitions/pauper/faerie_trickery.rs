pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTypes {
            kinds: 0,
            subtypes: &[],
            excluded_subtypes: &["Faerie"],
            targets_controlled_permanent: false,
        }),
        &[Instruction::CounterExile],
    ),
    ..CardRules::EMPTY
};
