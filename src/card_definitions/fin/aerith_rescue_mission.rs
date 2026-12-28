pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Take the Elevator — Create three 1/1 colorless Hero creature tokens.",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5328), 3)],
        },
        SpellMode {
            text: "Take 59 Flights of Stairs — Tap up to three target creatures. Put a stun counter on one of them.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 3,
            }),
            program: &[
                Instruction::Tap,
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::CountersOnTarget {
                        group: 0,
                        kind: CounterKind::Stun,
                        amount: 1,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
            ],
        },
    ]),
    ..CardRules::EMPTY
};
