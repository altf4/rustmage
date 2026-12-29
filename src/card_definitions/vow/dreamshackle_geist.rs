pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::optional_modes(&[
            SpellMode {
                text: "Choose no modes.",
                targets: TargetPlan::NONE,
                program: &[],
            },
            SpellMode {
                text: "Tap target creature.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::Tap],
            },
            SpellMode {
                text: "Target creature does not untap during its controller’s next untap step.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::PreventNextControllerUntap(Subject::Targets)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
