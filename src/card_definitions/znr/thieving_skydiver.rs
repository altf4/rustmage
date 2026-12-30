pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::ARTIFACT,
            amount: AmountValue::ChosenX,
            maximum: None,
        }),
        program: &[
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            },
            Instruction::AttachTargetEquipmentToEntering,
        ],
    }],
    extras: &CardExtras {
        kicker_x_minimum: Some(1),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
