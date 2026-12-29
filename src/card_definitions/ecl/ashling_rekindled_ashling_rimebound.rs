// Optional discard is paid at resolution; the two faces remain one physical card.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrTransforms,
            &Instruction::may_discard_to_draw(1, 1),
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Blue],
                    ))],
                    1,
                ),
                Instruction::TransformSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
