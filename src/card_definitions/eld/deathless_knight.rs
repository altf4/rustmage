pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Black,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 4]),
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::LifeGained {
                first_only: true,
                own_turn: false,
            },
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    )],
    ..CardRules::EMPTY
};
