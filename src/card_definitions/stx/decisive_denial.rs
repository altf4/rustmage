pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Fight",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
        SpellMode {
            text: "Counter a noncreature spell",
            targets: one(TargetRule::Spell {
                controller: CastRelation::Any,
                kinds: 0,
                excluded: 1,
            }),
            program: &[Instruction::CounterUnlessPay {
                cost: generic(3),
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
