const END_EXILE: TriggerCondition = TriggerCondition::AtStep {
    step: TriggerStep::EndCombat,
    relation: CastRelation::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
            program: &[
                Instruction::RollDice(DiceRollSpec::D20),
                Instruction::CreateTargetCopyTappedAttackingWithTrigger {
                    ability: 1,
                    nonlegendary: true,
                },
                Instruction::IfDieResult {
                    minimum: 15,
                    maximum: 20,
                    skip: 1,
                },
                Instruction::MayRollAgain,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CopiedTemplate(&END_EXILE),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileBattlefieldSource],
        },
    ],
    ..CardRules::EMPTY
};
