// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::copy_tokens_with(
                Subject::Source,
                1,
                CopyExceptions {
                    base: Some((1, 1)),
                    ..CopyExceptions::NONE
                },
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::OpponentTargetsControlledCreature,
            targets: one(TargetRule::OtherThanEventObject {
                base: &TargetRule::YOUR_CREATURE,
                excluded: None,
            }),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
