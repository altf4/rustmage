pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::CreateCopyTokenWithExceptions {
                subject: Subject::Source,
                amount: 1,
                exceptions: CopyExceptions {
                    base: Some((1, 1)),
                    ..CopyExceptions::NONE
                },
            }],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::SacrificeDiscardOrLoseLife {
                player: PlayerSet::Targeted,
                repetitions: AmountValue::Fixed(1),
                life: 3,
                exclude_target: false,
            }],
        },
    ],
    extras: &CardExtras {
        offspring_cost: Some(generic(3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
