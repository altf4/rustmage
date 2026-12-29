pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana_and_tap(generic(5))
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
