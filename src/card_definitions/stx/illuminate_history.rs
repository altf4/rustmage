pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardThenDraw {
                players: PlayerSet::Controller,
                count: DiscardCount::Any,
                bonus: 0,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
                minimum: 7,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5472), 1),
        ],
    ),
    ..CardRules::EMPTY
};
