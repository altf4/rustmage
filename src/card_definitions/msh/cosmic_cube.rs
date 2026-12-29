// Direct complete Oracle program with private resolution-time library casting.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YouAttack,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CastLibraryTopUpToAttackingPower(6),
                Instruction::BottomLookedLibraryRandom,
            ],
        },
    ],
    ..CardRules::EMPTY
};
