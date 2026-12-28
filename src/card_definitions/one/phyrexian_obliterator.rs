pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamagedBySourceTrackController,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::EventObjectController,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::DamageReceivedAmount,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
