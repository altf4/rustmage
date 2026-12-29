// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::damage_group(
        BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
        AmountValue::Fixed(3),
    )])],
    ..CardRules::EMPTY
};
