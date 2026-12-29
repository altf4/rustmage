const SUBTYPES: SearchFilter =
    SearchFilter::AnyOf(&[SearchFilter::Subtype("Elf"), SearchFilter::Subtype("Tyvar")]);
const WATCH: Instruction = Instruction::ScheduleAttackTriggerThisTurn { ability: 3 };
const SHRINK: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::DelayedControlledCreatureAttacksSubtypeAny(&["Elf"]),
    targets: one(TargetRule::OPPOSING_CREATURE),
    program: &[Instruction::grow(Subject::Targets, -1, -1)],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::MayReturnGraveyardPermanentMatching(&SUBTYPES),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::put_group_counters(
                BattlefieldGroup::ControlledPermanents(&[ControlledPermanentFilter {
                    subtype: Some("Elf"),
                    ..ControlledPermanentFilter::ANY
                }]),
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 3 }, &[WATCH]),
        SHRINK,
    ],
    ..CardRules::EMPTY
};
