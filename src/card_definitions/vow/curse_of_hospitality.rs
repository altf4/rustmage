pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::EnchantedPlayerAttackerKeywords(
            Keywords::TRAMPLE,
        )],
    }],
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer,
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::DamagedPlayer,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Grant(ExileGrant {
                recipient: ExileRecipient::Player(PlayerSet::EventObjectController),
                payment: ExilePayment::AnyColor,
                ..ExileGrant::play(ExileWindow::ThisTurn)
            }),
        }],
    )],
    ..CardRules::EMPTY
};
