// Whole Oracle: any creature returns to its owner; Harmonize uses the same target.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::RETURN_TO_HAND]),
    extras: &CardExtras {
        harmonize_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
