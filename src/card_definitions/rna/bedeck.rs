// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 3, -3)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11243)),
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Black, ChoiceColor::Red]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
