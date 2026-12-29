// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::nontoken(CREATURE_KIND)),
            targets: TargetPlan::NONE,
            program: &[Instruction::FlipUntilLossCopyEnteringCreature { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDelayedBattlefieldObjects],
        },
    ],
    ..CardRules::EMPTY
};
