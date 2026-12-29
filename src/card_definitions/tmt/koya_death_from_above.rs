// Complete typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
            program: &[
                Instruction::CaptureDelayedReturnTarget,
                Instruction::ScheduleStep {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    ability: 1,
                },
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[
                Instruction::MayPayMana {
                    cost: ManaCost::with_symbols(3, &[ChoiceColor::Black]),
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::ResolveDelayedReturn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
