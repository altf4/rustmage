// Direct typed behavior from the full frozen Oracle and pinned Java.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedSpellCastSourcePower,
        &[Instruction::COPY_SPELL],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::CopyNextInstantSorcery { ability: 0 }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        ),
    ],
    extras: &CardExtras {
        power_up_abilities: &[1],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
