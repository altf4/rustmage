// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[
                Instruction::ExileGraveyardCaptureMutantCopy,
                Instruction::CreateCapturedCopy,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyLinkedExiledAsMutant],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyLinkedExiledAsMutant],
        },
    ],
    ..CardRules::EMPTY
};
