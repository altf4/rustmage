pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesAttachedToCreature,
            &[Instruction::CopyUntilDetachedFromLinkedExile],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
