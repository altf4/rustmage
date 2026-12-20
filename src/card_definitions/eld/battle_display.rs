pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(16)), &[Instruction::Destroy]),
    extras: &CardExtras {
        adventure_parent: Some(Card(10483)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
