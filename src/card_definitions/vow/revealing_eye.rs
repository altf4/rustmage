pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTransforms,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[
            Instruction::RevealTargetHandMayDiscardNonland { skip_if_chosen: 1 },
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
