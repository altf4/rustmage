const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::BlinkCrewContributorsUntilEndStep,
    ])],
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        program: &[Instruction::Crew { minimum: 1 }],
        ..ABILITY
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 6,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
