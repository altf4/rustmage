pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colored(ChoiceColor::Red, 3),
                quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
            })],
        ),
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::discard_up_to_draw(3)]),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::CreateEmblems {
                players: PlayerSet::Controller,
                factory: Card::from_catalogue_id(12124),
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
