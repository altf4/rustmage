const CREATURE: SacrificeFilter = SacrificeFilter::CREATURE;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::sacrifice(PlayerSet::Controller, CREATURE, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    kinds: 0,
                    source_only: true,
                    ..CREATURE
                },
                own_turn: false,
            },
            &[
                Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::draw(1),
                Instruction::gain_life(2),
            ],
        ),
    ],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            1,
            &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Green],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
