pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardAnyDraw {
                players: PlayerSet::Controller,
                bonus: 0,
                required_all: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::GraveyardCards),
                minimum: 7,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5472), 1),
        ],
    ),
    ..CardRules::EMPTY
};
