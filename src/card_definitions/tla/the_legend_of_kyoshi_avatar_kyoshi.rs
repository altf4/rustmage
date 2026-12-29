// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[
                Instruction::RememberCount(AmountValue::Stat(StatValue::ControllerHandSize)),
                Instruction::AnimateEarthbendTargets,
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::RememberedCount,
                },
                Instruction::RegisterEarthbendReturn,
                Instruction::AddBasicLandType {
                    subject: Subject::Targets,
                    kind: BasicLandType::Island,
                },
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: false,
            }],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
