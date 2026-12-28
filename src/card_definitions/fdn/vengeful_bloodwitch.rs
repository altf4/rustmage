// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: false,
            nontoken: false,
            subtype: None,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
