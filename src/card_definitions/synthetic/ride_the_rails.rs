pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 2, 1)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2773)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
