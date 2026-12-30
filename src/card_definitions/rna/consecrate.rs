pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE, Instruction::draw(1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11332)),
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
