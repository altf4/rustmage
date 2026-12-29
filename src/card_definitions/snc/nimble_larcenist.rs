pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::RevealTargetHandChoose {
            kinds: 16 | 4 | 8,
            exile: true,
        }],
    }],
    ..CardRules::EMPTY
};
