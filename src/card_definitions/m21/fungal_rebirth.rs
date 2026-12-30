const PERMANENT_IN_YOUR_GRAVEYARD: TargetRule = TargetRule::in_your_graveyard(PERMANENT_KINDS);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(PERMANENT_IN_YOUR_GRAVEYARD),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CreaturesDiedThisTurn),
                minimum: 1,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(6979), 2),
        ],
    ),
    ..CardRules::EMPTY
};
