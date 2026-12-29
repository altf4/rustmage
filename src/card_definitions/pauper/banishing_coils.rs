pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(16 | 32)), &[Instruction::Exile]),
    extras: &CardExtras {
        adventure_parent: Some(Card(16545)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
