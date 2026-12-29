pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::draw(1),
            Instruction::DiscardThenReturnLand { tapped: true },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::LANDFALL,
            },
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        1,
                        &[ChoiceColor::Blue, ChoiceColor::Green],
                    ))],
                    1,
                ),
                Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
