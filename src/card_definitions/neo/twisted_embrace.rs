const ENCHANT: AuraSpec = AuraSpec {
    kinds: 1 | 16,
    relation: CastRelation::You,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
        condition: StatValue::AttachedPermanentIsCreature,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 1,
                toughness: 1,
            },
            keywords: Keywords::NONE,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::your_permanent(1 | 16))),
    aura: Some(ENCHANT),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND)),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
