pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Each player sacrifices a creature.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::sacrifice(
                        PlayerSet::Each,
                        SacrificeFilter::CREATURE,
                        1,
                    )],
                },
                SpellMode {
                    text: "Draw a card and lose 1 life.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::draw(1), Instruction::lose_life(1)],
                },
                SpellMode {
                    text: "Transform Henrika.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::TransformSource],
                },
            ],
            selection: ModeSelection::Once,
        }],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
