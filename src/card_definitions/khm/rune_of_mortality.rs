const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::DEATHTOUCH,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PERMANENT)),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentIsCreature,
                bonus: BONUS,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::EnchantedEquipmentGrantsBonus(BONUS)],
        },
    ],
    ..CardRules::EMPTY
};
