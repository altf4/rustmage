pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CopyNextInstantSorcery { ability: 0 }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedInstantSorceryCastManaValueAtMost { maximum: 4 },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCapturedSpell {
            count: SpellCopyCount::One,
            retarget: true,
        }],
    }],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
