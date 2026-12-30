pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[Instruction::damage(6)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11328)),
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Green])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
