pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    keywords: Keywords::MENACE.union(Keywords::DEATHTOUCH),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::up_to(1, TargetRule::PERMANENT),
            program: &[Instruction::RemoveAllCounters],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::NoCombatDamageSinceLastOwnTurn,
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1), Instruction::lose_life(1)],
        },
    ],
    ..CardRules::EMPTY
};
