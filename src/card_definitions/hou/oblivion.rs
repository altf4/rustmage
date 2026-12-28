// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::Discard(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17473)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
