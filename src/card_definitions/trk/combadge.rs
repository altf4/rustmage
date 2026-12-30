// Oracle and official release notes reviewed; no pinned XMage class exists.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::SelfCast, &[Instruction::COPY_SPELL]),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::OtherControlledCreatureWithAttachedSubtype("Communicator"),
                event: &TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
            },
            &[Instruction::cannot_be_blocked(Subject::Source)],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(1)],
    }],
    ..CardRules::EMPTY
};
