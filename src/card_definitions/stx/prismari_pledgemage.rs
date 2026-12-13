pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[Instruction::AttackWithoutDefenderThisTurn],
    }],
    keywords: Keywords::DEFENDER,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [0, 1, 0, 1, 0, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 2, 0, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
