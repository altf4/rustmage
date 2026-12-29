// Full front-face mill and Elf-card condition, evaluated after the mill completes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::DEATHTOUCH,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrTransforms,
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::If {
                    guard: StepGuard::at_least(
                        StatValue::Count(CountFilter {
                            subtype: Some("Elf"),
                            ..CountFilter::in_your_graveyard(0)
                        }),
                        1,
                    ),
                    skip: 1,
                },
                Instruction::gain_life(2),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Black],
                    ))],
                    1,
                ),
                Instruction::TransformSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
