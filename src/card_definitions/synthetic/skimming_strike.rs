pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets), Instruction::draw(1)],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(1089)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
