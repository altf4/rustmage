pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::VentureIntoDungeon(&[
            Card::from_catalogue_id(8693),
            Card::from_catalogue_id(8694),
            Card::from_catalogue_id(8695),
        ])],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::attachment_stats(-2, -2),
            StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::DungeonsCompleted(None),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: -3,
                        toughness: -3,
                    },
                    keywords: Keywords::NONE,
                },
            },
        ],
    }],
    aura: Some(AuraSpec::CREATURE),

    ..CardRules::EMPTY
};
