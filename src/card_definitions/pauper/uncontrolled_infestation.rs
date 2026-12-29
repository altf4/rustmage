pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::LAND,
        predicate: &TargetPredicate::Nonbasic,
    })),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedPermanentBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],
    extras: &CardExtras {
        enchant_restriction: Some(EnchantRestriction::Nonbasic),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
