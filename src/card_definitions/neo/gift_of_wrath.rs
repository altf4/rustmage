const ENCHANT: AuraSpec = AuraSpec {
    kinds: CREATURE_KIND | ARTIFACT_KIND,
    relation: CastRelation::Any,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
        condition: StatValue::AttachedPermanentIsCreature,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 2,
                toughness: 2,
            },
            keywords: Keywords::MENACE,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_CREATURE)),
    aura: Some(ENCHANT),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(7499), 1)],
    }],
    ..CardRules::EMPTY
};
