// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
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
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Mouse"),
            }),
            program: &[Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: &[Keywords::DOUBLE_STRIKE, Keywords::TRAMPLE],
            }],
        },
    ],
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
