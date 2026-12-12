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
        program: &[Instruction::ModalUpToStat {
            modes: &[
                SpellMode {
                    text: "Choose no modes.",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Tap target creature.",
                    targets: one(TargetRule::Creature),
                    program: &[Instruction::Tap],
                },
                SpellMode {
                    text: "Target creature does not untap during its controller’s next untap step.",
                    targets: one(TargetRule::Creature),
                    program: &[Instruction::PreventNextControllerUntap(Subject::Targets)],
                },
            ],
            counts: &[0, 1, 1],
            maximum: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
