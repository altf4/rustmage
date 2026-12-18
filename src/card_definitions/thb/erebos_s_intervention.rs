pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets -X/-X until end of turn. You gain X life.",
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::GrowScaled {
                    subject: Subject::Targets,
                    amount: AmountValue::ChosenX,
                    power: -1,
                    toughness: -1,
                },
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
            ],
        },
        SpellMode {
            text: "Exile up to twice X target cards from graveyards.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: usize::MAX,
            }),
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
