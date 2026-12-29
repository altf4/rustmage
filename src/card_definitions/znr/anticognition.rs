const OPPONENT_GRAVEYARD: StatValue =
    StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND | PLANESWALKER_KIND)),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(OPPONENT_GRAVEYARD),
                minimum: 8,
                skip: 3,
            },
            Instruction::Counter,
            Instruction::scry(2),
            Instruction::Skip(1),
            Instruction::counter_unless_pay::<2>(CounterSubject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
