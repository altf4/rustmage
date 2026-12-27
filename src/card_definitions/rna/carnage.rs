// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::Damage(3),
            Instruction::Discard(PlayerSet::Targeted, 2),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11251)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
