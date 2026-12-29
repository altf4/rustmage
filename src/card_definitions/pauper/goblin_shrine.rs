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
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Subtype("Goblin")],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: GroupDamagePlayers::None,
                target_amount: 0,
            },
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
