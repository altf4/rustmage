pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::prevent_blocking(Subject::Targets)],
    ),
    extras: &CardExtras {
        additional_target_mana: Some(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
