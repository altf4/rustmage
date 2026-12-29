// Direct typed behavior from the pinned Oracle and complete XMage sources.
const ELVES: AmountValue = AmountValue::Stat(StatValue::Sum(&[
    StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: Some("Elf"),
        basic: false,
        other: false,
        cards_only: false,
    }),
    StatValue::Count(CountFilter {
        zone: CountZone::Graveyard,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: Some("Elf"),
        basic: false,
        other: false,
        cards_only: true,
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
