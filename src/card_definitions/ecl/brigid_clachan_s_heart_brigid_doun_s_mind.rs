// Both immutable faces use one physical Oracle identity and retain their object when transformed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrTransforms,
            &[Instruction::create_tokens(Card(5306), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Green],
                    ))],
                    1,
                ),
                Instruction::TransformSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
