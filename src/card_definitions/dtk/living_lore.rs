const LINKED_MANA_VALUE: StatExpr = StatExpr {
    value: StatValue::LinkedExileManaValue,
    multiplier: 1,
    offset: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),

    extras: &CardExtras {
        entry_link_graveyard_exile: Some(SearchFilter::Kinds(INSTANT_KIND | SORCERY_KIND)),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(LINKED_MANA_VALUE),
            toughness: Some(LINKED_MANA_VALUE),
        })],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtCombatDamage,
        &[
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::CastOneLinkedDuringResolution,
        ],
    )],
    ..CardRules::EMPTY
};
