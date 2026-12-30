pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(LAND_KIND | ARTIFACT_KIND)),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
