pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::CounterUnlessPay {
                subject: CounterSubject::Targets,
                costs: &[ResolutionCost::generic(AmountValue::ChosenX)],
                exile: false,
                unpaid_skip: 0,
            },
            Instruction::DamagePlayers(PlayerSet::TargetController, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
