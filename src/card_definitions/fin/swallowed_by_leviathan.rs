// Direct typed behavior from the pinned Oracle and XMage sources.
const GRAVEYARD_CARDS: CountFilter = CountFilter::in_your_graveyard(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::surveil(2),
            Instruction::CounterUnlessPay {
                subject: CounterSubject::Targets,
                costs: &[ResolutionCost::generic(AmountValue::Stat(
                    StatValue::Count(GRAVEYARD_CARDS),
                ))],
                exile: false,
                unpaid_skip: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
