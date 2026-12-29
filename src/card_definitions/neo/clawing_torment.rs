const ENCHANT: AuraSpec = AuraSpec {
    kinds: CREATURE_KIND | ARTIFACT_KIND,
    relation: CastRelation::Any,
};
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedPermanentIsCreature,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: -1,
                    toughness: -1,
                },
                keywords: Keywords::CANT_BLOCK,
            },
        }],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_CREATURE)),
    aura: Some(ENCHANT),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::YOUR_UPKEEP),
        targets: TargetPlan::NONE,
        program: &[Instruction::lose_life(1)],
    }],
    ..CardRules::EMPTY
};
