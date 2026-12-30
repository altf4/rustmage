pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::attacks(&[Instruction::AddCombatRed(
        AmountValue::Fixed(2),
    )])],
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(8)),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
