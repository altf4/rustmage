const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        kicker_cost: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::CreateSourceCopyWithStartingLoyalty {
            loyalty: 1,
            nonlegendary: true,
        }],
    )],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::scry(2)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            program: &[Instruction::DrawRevealAndRemoveSourceLoyalty],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
