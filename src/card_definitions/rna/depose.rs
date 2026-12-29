pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets), Instruction::draw(1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11179)),
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
