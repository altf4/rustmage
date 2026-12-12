pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }))),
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
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::DamagedPlayer,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantExiledResultAnyColorPlayTo(PlayerSet::EventObjectController),
        ],
    }],
    ..CardRules::EMPTY
};
