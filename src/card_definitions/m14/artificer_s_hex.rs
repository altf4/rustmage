pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::PERMANENT,
        predicate: &TargetPredicate::Subtype("Equipment"),
    })),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Equipment"),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::EnchantedEquipmentHasCreature,
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::DestroyEnchantedEquipmentBearer],
    )],
    ..CardRules::EMPTY
};
