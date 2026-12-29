pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(16 | 32)), &[Instruction::DESTROY]),
    extras: &CardExtras {
        has_conspire: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
