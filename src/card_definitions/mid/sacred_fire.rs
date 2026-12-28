pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::damage(2), Instruction::gain_life(2)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 4,
            colored: [1, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
