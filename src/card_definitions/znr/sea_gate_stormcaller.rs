const fn spell_copy(program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::DelayedInstantSorceryCastManaValueAtMost { maximum: 2 },
        targets: TargetPlan::NONE,
        program,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::IfAmountAtLeast {
                value: AmountValue::KickerCount,
                minimum: 1,
                skip: 2,
            },
            Instruction::CopyNextInstantSorcery { ability: 2 },
            Instruction::Skip(1),
            Instruction::CopyNextInstantSorcery { ability: 1 },
        ]),
        spell_copy(&[Instruction::COPY_SPELL]),
        spell_copy(&[Instruction::copy_spell(SpellCopyCount::Fixed(2))]),
    ],
    ..CardRules::EMPTY
};
