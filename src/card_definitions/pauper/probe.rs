pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::Discard(PlayerSet::Controller, 2),
            Instruction::IfKicked { skip: 1 },
            Instruction::Discard(PlayerSet::Targeted, 2),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
        }),
        kicked_targets: Some(one(TargetRule::Player {
            opponent_only: false,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
