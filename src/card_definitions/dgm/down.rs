pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19991)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
