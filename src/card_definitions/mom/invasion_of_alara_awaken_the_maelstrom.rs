pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 7,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileUntilNonlandsCastOneThenHand {
            count: printed_nonzero!(2),
            maximum_mana_value: 4,
        },
    ])],
    ..CardRules::EMPTY
};
