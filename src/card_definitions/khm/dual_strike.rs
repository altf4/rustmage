pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CopyNextInstantSorcery { ability: 0 }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedInstantSorceryCastManaValueAtMost { maximum: 4 },
        &[Instruction::COPY_SPELL],
    )],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::RED),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
