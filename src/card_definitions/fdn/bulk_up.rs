pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::double_power(Subject::Targets)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Red; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
