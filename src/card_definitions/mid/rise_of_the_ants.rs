pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(8113), 2),
            Instruction::gain_life(2),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(6, &[ChoiceColor::Green; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
