pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE, Instruction::draw(1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11332)),
        cost_alternatives: &[ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
