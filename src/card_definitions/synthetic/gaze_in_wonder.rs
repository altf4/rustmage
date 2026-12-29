pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4859)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
