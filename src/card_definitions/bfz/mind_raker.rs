pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayProcessExiled { amount: 1, skip: 1 },
        Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
    ])],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
