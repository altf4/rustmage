// Direct typed behavior from pinned Oracle and XMage sources.
const SQUIRRELS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Squirrel"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Permanent,
                count: MilledCount::Range {
                    minimum: 0,
                    maximum: 1,
                },
                destination: MilledDestination::HandAndCountSubtype("Squirrel"),
            }),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: SQUIRRELS,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::create_tokens(Card(5246), 1),
        ],
    ),
    ..CardRules::EMPTY
};
