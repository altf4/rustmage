pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
            &[Instruction::CreateTokensThenCleanup {
                token: Card::from_catalogue_id(9835),
                amount: AmountValue::Fixed(1),
                attacking: true,
                cleanup:
                    rustmage_card_types::engine::temporary_tokens::TokenCleanup::EndCombatExile {
                        ability: 1,
                    },
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};
