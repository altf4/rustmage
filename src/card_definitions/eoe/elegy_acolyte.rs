pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1), Instruction::lose_life(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::VoidActive,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5309), 1)],
        },
    ],
    ..CardRules::EMPTY
};
