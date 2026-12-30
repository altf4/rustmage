pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::LAND), &[Instruction::DESTROY]),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Red; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
