pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(16 | 32)), &[Instruction::EXILE]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
        }),
        kicked_targets: Some(one(TargetRule::NONLAND_PERMANENT)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
