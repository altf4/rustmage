// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::Count(CountFilter::controlled(CREATURE_KIND)), 1),
            event: &TriggerCondition::SelfCast,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::may(1), Instruction::COPY_SPELL],
    }],
    ..CardRules::EMPTY
};
