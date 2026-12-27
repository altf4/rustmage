pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(65)), &[Instruction::Damage(5)]),
    extras: &CardExtras {
        has_delve: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
