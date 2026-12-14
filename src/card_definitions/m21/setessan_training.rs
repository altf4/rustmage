const ENCHANT: AuraSpec = AuraSpec {
    kinds: 1,
    relation: 0,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 1,
            toughness: 0,
        },
        keywords: Keywords::TRAMPLE,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::creature_you_control())),
    aura: Some(ENCHANT),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(ENCHANT.bonus.stats),
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
        ],
    }],
    ..CardRules::EMPTY
};
