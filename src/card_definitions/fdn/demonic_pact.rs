pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "This enchantment deals 4 damage to any target and you gain 4 life.",
                    targets: one(TargetRule::Any),
                    program: &[Instruction::damage(4), Instruction::gain_life(4)],
                },
                SpellMode {
                    text: "Target opponent discards two cards.",
                    targets: one(TargetRule::OPPONENT),
                    program: &[Instruction::Discard(
                        PlayerSet::Targeted,
                        AmountValue::Fixed(2),
                    )],
                },
                SpellMode {
                    text: "Draw two cards.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::draw(2)],
                },
                SpellMode {
                    text: "You lose the game.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::LoseGame(PlayerSet::Controller)],
                },
            ],
            selection: ModeSelection::Once,
        }],
    }],
    ..CardRules::EMPTY
};
