pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[Instruction::prevent_blocking(Subject::Targets)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(380)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
