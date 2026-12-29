pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::OwnerLibraryNthFromTop(1)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(7, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
