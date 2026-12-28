pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::Damage(3)]),
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 1,
            cost: ManaCost {
                generic: 0,
                colored: [0, 0, 0, 1, 0, 0],
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
