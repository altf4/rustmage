pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Scry(2),
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::IfKicked { skip: 1 },
            Instruction::MayPutHandLand {
                tapped: false,
                skip: 0,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
