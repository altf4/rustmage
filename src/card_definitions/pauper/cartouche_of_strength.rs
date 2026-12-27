const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 1,
        toughness: 1,
    },
    keywords: Keywords::TRAMPLE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::creature_you_control())),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: 0,
        bonus: BONUS,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            min_mana: 0,
            max_mana: u32::MAX,
            tapped: false,
        }),
        program: &[Instruction::May { skip: 1 }, Instruction::FightAttached],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS.stats),
            StaticAbilityFragment::AttachmentKeywords(BONUS.keywords),
        ],
    }],

    ..CardRules::EMPTY
};
