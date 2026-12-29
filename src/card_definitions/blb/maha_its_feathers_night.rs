pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::CounterRelatedUnlessDiscard { alternative: None }],
    )],
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Base,
        fragments: &[StaticAbilityFragment::LiveBase(
            0,
            LiveStaticEffect {
                recipients: LiveStatRecipients::Creatures {
                    relation: CastRelation::Opponent,
                    other: false,
                    enchanted_by_controller: false,
                },
                condition: None,
                power: None,
                toughness: Some(LiveStatValue::Fixed(1)),
                bonus_power: 0,
                bonus_toughness: 0,
                keywords: Keywords::NONE,
                cannot_block_subtype: None,
            },
        )],
    }],
    extras: &CardExtras {
        live_static_effects: &[LiveStaticEffect {
            recipients: LiveStatRecipients::Creatures {
                relation: CastRelation::Opponent,
                other: false,
                enchanted_by_controller: false,
            },
            condition: None,
            power: None,
            toughness: Some(LiveStatValue::Fixed(1)),
            bonus_power: 0,
            bonus_toughness: 0,
            keywords: Keywords::NONE,
            cannot_block_subtype: None,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
