const WINGSPAN: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 2,
        toughness: 2,
    },
    keywords: Keywords::FLYING,
};
const AURA_ABILITIES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(WINGSPAN.stats),
        StaticAbilityFragment::AttachmentKeywords(WINGSPAN.keywords),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: WINGSPAN,
    }),
    extras: &CardExtras {
        has_convoke: true,
        static_ability_groups: AURA_ABILITIES,
        ..CardExtras::EMPTY
    },
    static_groups: AURA_ABILITIES,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
