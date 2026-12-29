pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets -X/-X until end of turn. You gain X life.",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::Grow {
                    subject: Subject::Targets,
                    amount: AmountValue::ChosenX,
                    power: -1,
                    toughness: -1,
                },
                Instruction::GainLife(PlayerSet::Controller, AmountValue::ChosenX),
            ],
        },
        SpellMode {
            text: "Exile up to twice X target cards from graveyards.",
            targets: TargetPlan::up_to(usize::MAX, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[
                Instruction::UpToTargets(AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                }),
                Instruction::ExileGraveTargets,
            ],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
