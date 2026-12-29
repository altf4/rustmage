pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(0)),
        &[Instruction::Tap(Subject::Targets), Instruction::draw(1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(16539)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
