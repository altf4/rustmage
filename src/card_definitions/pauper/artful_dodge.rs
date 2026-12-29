pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::cannot_be_blocked(Subject::Targets)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
