pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::LookTargetHandMayExileNonlandWithPlaySurcharge(
            std::num::NonZeroU32::new(2).unwrap(),
        )],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
