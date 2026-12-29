pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(2, &[ChoiceColor::Blue]), 3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
