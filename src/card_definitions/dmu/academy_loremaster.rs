pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Draw,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDrawForPlayer {
                player: PlayerSet::Active,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(1)),
            Instruction::IncreaseSpellGenericCostThisTurn(PlayerSet::Active, 2),
        ],
    }],
    ..CardRules::EMPTY
};
