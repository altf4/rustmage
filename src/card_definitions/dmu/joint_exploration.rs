pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::scry(2),
            Instruction::draw(1),
            Instruction::IfKicked { skip: 1 },
            Instruction::MayPutHandLand {
                tapped: false,
                skip: 0,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::GREEN),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
