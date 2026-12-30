// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    extras: &CardExtras::TRANSFORMING,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::create_tokens(Card::from_catalogue_id(15992), 1),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_UPKEEP,
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
            },
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
