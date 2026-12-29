pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(4))],
    ),
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 3,
                colored: [0, 1, 0, 0, 0, 0],
            },
            4,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
