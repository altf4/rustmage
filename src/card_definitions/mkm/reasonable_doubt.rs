pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::SPELL),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        &[
            Instruction::counter_unless_pay(CounterSubject::Targets, 2),
            Instruction::SelectGroup(1),
            Instruction::Suspect {
                subject: Subject::Targets,
            },
        ],
    ),
    ..CardRules::EMPTY
};
