pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            exile_self: true,
            ..ActivationCost::mana(generic(5))
        },
        &[
            Instruction::ShuffleGraveyardIntoLibraryCount {
                excluded_kinds: LAND_KIND,
            },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    )],
    ..CardRules::EMPTY
};
