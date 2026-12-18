const BONUS: Stats = Stats {
    power: 3,
    toughness: 3,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: BONUS,
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachedCreatureAttacksEachCombat,
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(PlayerSet::EventPlayer, 3)],
    }],
    ..CardRules::EMPTY
};
