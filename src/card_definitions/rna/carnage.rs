// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::damage(3),
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11251)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
