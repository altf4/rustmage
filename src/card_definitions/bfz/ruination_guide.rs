pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::DamagedPlayer,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Only,
        }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::OtherControlledColorlessCreatureBonus(Stats {
                power: 1,
                toughness: 0,
            }),
        ],
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
