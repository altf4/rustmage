const RABBIT_AND_SCRY: &[Instruction] = &[
    Instruction::create_tokens(Card(5285), 1),
    Instruction::scry(1),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(RABBIT_AND_SCRY),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter::SOURCE,
                own_turn: false,
            },
            RABBIT_AND_SCRY,
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
