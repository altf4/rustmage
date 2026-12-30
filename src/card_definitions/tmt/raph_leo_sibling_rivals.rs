// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::FirstCombatPhase,
            event: &TriggerCondition::SelfAttacks,
        },
        targets: TargetPlan::between(
            1,
            2,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
        ),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::AdditionalCombat,
        ],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(1, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
