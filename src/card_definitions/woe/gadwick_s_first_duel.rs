// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::CreateRole {
                token: Card(5263),
                subject: Subject::Targets,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::scry(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::CopyNextInstantSorcery { ability: 3 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedInstantSorceryCastManaValueAtMost { maximum: 3 },
            &[Instruction::COPY_SPELL],
        ),
    ],
    ..CardRules::EMPTY
};
