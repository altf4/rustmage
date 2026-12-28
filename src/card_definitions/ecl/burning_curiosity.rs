// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfBlighted { skip: 2 },
            Instruction::exile_and_play_through_next_turn(3),
            Instruction::Skip(1),
            Instruction::exile_and_play_through_next_turn(2),
        ],
    ),
    extras: &CardExtras {
        blight: Some(BlightSpec {
            amount: 1,
            normal_modes: 0,
            paid_modes: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
