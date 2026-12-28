// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::SacrificeScaled {
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
            },
            Instruction::If {
                guard: StepGuard::Threshold {
                    value: StepValue::GreatestCreaturePower,
                    minimum: Some(4),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 4),
        ],
    ),

    ..CardRules::EMPTY
};
