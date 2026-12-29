pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(1566)),
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
