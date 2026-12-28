const LIVE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreaturesOfSubtypeWhileAttachedToBasic {
        subtype: "Goblin",
        land_type: "Mountain",
    },
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(2))),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: BONUS,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            predicate: &TargetPredicate::Subtype("Goblin"),
            effect: BattlefieldGroupEffect::Damage(1),
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, LIVE)],
    }],
    extras: &CardExtras {
        live_static_effects: &[LIVE],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
