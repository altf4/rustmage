pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::SacrificeSourceUnlessEscaped]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[
                Instruction::gain_life(3),
                Instruction::draw(1),
                Instruction::MayPutHandLand {
                    tapped: false,
                    skip: 0,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            5,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
