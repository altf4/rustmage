pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Fight",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::creature_you_control()),
                TargetSpec::one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
            ]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
        SpellMode {
            text: "Counter a noncreature spell",
            targets: one(TargetRule::SpellKinds {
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
