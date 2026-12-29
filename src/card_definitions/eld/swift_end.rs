pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::DESTROY, Instruction::lose_life(2)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10454)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
