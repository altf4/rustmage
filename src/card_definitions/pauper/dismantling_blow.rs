pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(48)),
        &[
            Instruction::Destroy,
            Instruction::IfKicked { skip: 1 },
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 1, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
