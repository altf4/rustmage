pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtLeast(3)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::DamagedPlayer,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedExileManaValue),
            Instruction::GrantExiled(ExileGrant {
                payment: ExilePayment::AnyColor,
                ..ExileGrant::cast(ExileWindow::ThisTurn)
            }),
        ],
    )],
    ..CardRules::EMPTY
};
