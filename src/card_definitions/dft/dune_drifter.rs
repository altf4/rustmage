// Entry triggers retain the X paid for this spell; noncast entry uses zero.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND | ARTIFACT_KIND),
            amount: AmountValue::ChosenX,
            maximum: None,
        }),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        x_symbols: 1,
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
