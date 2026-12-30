// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::SosPestToken, 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::ControlledCreatureDiedThisTurn, 1),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::draw(1)],
        ),
    ],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Green],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
