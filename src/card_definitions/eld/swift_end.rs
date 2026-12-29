pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[Instruction::Destroy, Instruction::lose_life(2)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10454)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
