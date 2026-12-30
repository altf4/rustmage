pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(7, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
