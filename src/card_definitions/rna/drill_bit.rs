// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::RevealHandDiscard { excluded_kinds: 2 }],
    ),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
