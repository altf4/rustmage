// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            program: &[Instruction::GrantUntilEndTurn { ability: 1 }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::ReturnDeath(
                ReturnDeathFilter::SourceWithoutCounter(CounterKind::MinusOne),
            )),
            &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
        ),
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::RemoveAnyTargetCounters],
        )
    }],
    ..CardRules::EMPTY
};
