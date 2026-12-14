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
        one(TargetRule::SpellKinds {
            kinds: 1 | 64,
            excluded: 0,
        }),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(OPPONENT_GRAVEYARD),
                minimum: 8,
                skip: 3,
            },
            Instruction::Counter,
            Instruction::Scry(2),
            Instruction::Skip(1),
            Instruction::CounterUnlessPay {
                cost: generic(2),
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
