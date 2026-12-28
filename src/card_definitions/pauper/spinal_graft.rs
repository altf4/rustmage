const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 3,
        toughness: 3,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureTargeted { spells_only: false },
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanentWithoutRegeneration],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS.stats)],
    }],

    ..CardRules::EMPTY
};
