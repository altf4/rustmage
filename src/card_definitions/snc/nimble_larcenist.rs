pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::RevealTargetHandChoose {
            kinds: 16 | 4 | 8,
            exile: true,
        }],
    }],
    ..CardRules::EMPTY
};
