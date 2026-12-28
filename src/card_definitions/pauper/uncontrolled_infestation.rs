const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &object(2),
        predicate: &TargetPredicate::Nonbasic,
    })),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: BONUS,
    }),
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
