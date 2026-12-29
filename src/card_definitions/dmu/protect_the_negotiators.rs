pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::IfKicked { skip: 1 },
            Instruction::create_tokens(Card::from_catalogue_id(5318), 1),
            Instruction::CounterUnlessPay {
                subject: CounterSubject::Targets,
                costs: &[ResolutionCost::generic(AmountValue::Stat(
                    StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                ))],
                exile: false,
                unpaid_skip: 0,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
