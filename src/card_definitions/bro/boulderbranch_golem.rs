pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::SourcePower,
        )],
    }],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6962)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
