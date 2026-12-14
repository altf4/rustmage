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
        kicker_cost: Some(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 4,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::KickerCount,
                    minimum: 1,
                    skip: 2,
                },
                Instruction::CopyNextInstantSorcery { ability: 2 },
                Instruction::Skip(1),
                Instruction::CopyNextInstantSorcery { ability: 1 },
            ],
        },
        spell_copy(&[Instruction::CopyCapturedSpell {
            count: SpellCopyCount::One,
            retarget: true,
        }]),
        spell_copy(&[Instruction::CopyCapturedSpell {
            count: SpellCopyCount::Fixed(2),
            retarget: true,
        }]),
    ],
    ..CardRules::EMPTY
};
