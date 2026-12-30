// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::If {
                guard: StepGuard::SourceSneakedThisTurn,
                skip: 2,
            },
            Instruction::EXILE,
            Instruction::Skip(1),
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
        ],
    }],
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Black],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
