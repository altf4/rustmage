// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CastTiming(CastFilter::Subtype("Aura")),
            StaticAbilityFragment::CastTiming(CastFilter::Subtype("Equipment")),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Equipment"])),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::may_if(OptionalCondition::EnteringEquipmentCanAttachToTarget, 1),
            Instruction::AttachEnteringEquipmentToTarget,
        ],
    }],
    ..CardRules::EMPTY
};
