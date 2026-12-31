const COLORLESS_CREATURE_POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::ControlledColorlessCreatures,
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(
            COLORLESS_CREATURE_POWER,
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::DamagedPlayer,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Only,
        }],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
