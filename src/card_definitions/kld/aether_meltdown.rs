pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CreatureOrVehicle(CastRelation::Any))),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Vehicle"),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        },
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(-4, 0)],
    }],
    ..CardRules::EMPTY
};
