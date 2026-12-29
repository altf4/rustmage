// Direct typed behavior from the pinned Oracle and complete XMage sources.
const ELVES: AmountValue = AmountValue::Stat(StatValue::Sum(&[
    StatValue::Count(CountFilter {
        subtype: Some("Elf"),
        ..CountFilter::controlled(0)
    }),
    StatValue::Count(CountFilter {
        subtype: Some("Elf"),
        ..CountFilter::in_your_graveyard(0)
    }),
]));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            Instruction::Grow {
                subject: Subject::Targets,
                amount: ELVES,
                power: 1,
                toughness: 0,
            },
            Instruction::SelectGroup(1),
            Instruction::Grow {
                subject: Subject::Targets,
                amount: ELVES,
                power: 0,
                toughness: -1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
