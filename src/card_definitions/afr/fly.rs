pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::VentureIntoDungeon(&[
            Card::from_catalogue_id(8693),
            Card::from_catalogue_id(8694),
            Card::from_catalogue_id(8695),
        ])],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
            StaticAbilityFragment::AttachmentTrigger(0),
        ],
    }],
    aura: Some(AuraSpec::CREATURE),

    ..CardRules::EMPTY
};
