pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::damage_amount(
            AmountValue::TargetPlayerHandSize,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20066)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
