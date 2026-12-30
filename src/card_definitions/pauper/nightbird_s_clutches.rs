pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[Instruction::prevent_blocking(Subject::Targets)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
