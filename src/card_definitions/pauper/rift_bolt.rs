pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(3)]),
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 1,
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Red]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
