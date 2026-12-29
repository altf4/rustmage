pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 2, 2)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11465)),
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
