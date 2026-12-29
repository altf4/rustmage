pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::draw(1),
            Instruction::IfKicked { skip: 1 },
            Instruction::gain_life(3),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::WHITE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
