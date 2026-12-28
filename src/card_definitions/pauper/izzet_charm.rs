pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target noncreature spell unless its controller pays {2}.",
            targets: one(TargetRule::SpellKinds {
                kinds: 0,
                excluded: 1,
            }),
            program: &[Instruction::CounterUnlessPay {
                cost: generic(2),
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        SpellMode {
            text: "Izzet Charm deals 2 damage to target creature.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Damage(2)],
        },
        SpellMode {
            text: "Draw two cards, then discard two cards.",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::Discard(PlayerSet::Controller, 2),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
