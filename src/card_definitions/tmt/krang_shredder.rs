// Complete typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[Instruction::ExileOpponentUntilNonlandLinked],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::PermanentLeftBattlefieldThisTurn,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::CastOneLinkedDuringResolution],
        ),
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
