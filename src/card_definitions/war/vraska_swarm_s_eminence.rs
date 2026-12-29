// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::loyalty(-2),
            &[Instruction::create_tokens(
                Card::from_catalogue_id(11158),
                1,
            )],
        )
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledDeathtouchCreatureDamagesPlayerOrPlaneswalker,
        &[Instruction::put_counters(
            Subject::DamageDealer,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
