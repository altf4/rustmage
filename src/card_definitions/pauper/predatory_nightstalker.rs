pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::CREATURE, 1),
        ],
    }],
    ..CardRules::EMPTY
};
