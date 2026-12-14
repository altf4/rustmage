const SUBTYPES: SearchFilter =
    SearchFilter::AnyOf(&[SearchFilter::Subtype("Elf"), SearchFilter::Subtype("Tyvar")]);
const WATCH: Instruction = Instruction::ScheduleAttackTriggerThisTurn { ability: 3 };
const SHRINK: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::DelayedControlledCreatureAttacksSubtypeAny(&["Elf"]),
    targets: one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1,
        relation: 1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }),
    program: &[Instruction::Grow {
        subject: Subject::Targets,
        power: -1,
        toughness: -1,
    }],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
                Instruction::MayReturnGraveyardPermanentMatching(&SUBTYPES),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutControlledPermanentCounterBatch(&[(
                ControlledPermanentFilter {
                    subtype: Some("Elf"),
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::PlusOne,
                1,
            )])],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[WATCH],
        },
        SHRINK,
    ],
    ..CardRules::EMPTY
};
