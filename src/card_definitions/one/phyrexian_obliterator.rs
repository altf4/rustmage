pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamagedBySourceTrackController,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::EventObjectController,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::DamageReceivedAmount,
            optional_skip: None,
        }],
    )],
    ..CardRules::EMPTY
};
