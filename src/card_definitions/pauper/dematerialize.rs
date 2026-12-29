pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::PERMANENT), &[Instruction::RETURN_TO_HAND]),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
