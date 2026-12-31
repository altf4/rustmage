pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::tap(&[
        Instruction::draw(1),
        Instruction::discard(1),
        Instruction::IfAmountAtLeast {
            value: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(0))),
            minimum: 5,
            skip: 1,
        },
        Instruction::ExileBattlefieldSourceReturn {
            transformed: true,
            under_owner: true,
        },
    ])],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
