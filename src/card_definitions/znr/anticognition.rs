const OPPONENT_GRAVEYARD: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 1,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(1 | PLANESWALKER_KIND)),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(OPPONENT_GRAVEYARD),
                minimum: 8,
                skip: 3,
            },
            Instruction::Counter,
            Instruction::scry(2),
            Instruction::Skip(1),
            Instruction::counter_unless_pay(CounterSubject::Targets, 2),
        ],
    ),
    ..CardRules::EMPTY
};
