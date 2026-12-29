pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::IfOtherLandsAtLeast(2),
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue])),
            &[
                Instruction::AnimateSourceColored(
                    AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Giant"]),
                        base: Some((7, 7)),
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    2,
                ),
                Instruction::GrantSourceTriggerUntilEndOfTurn(0),
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<3>(
            CounterSubject::Related,
        )],
    )],
    ..CardRules::EMPTY
};
