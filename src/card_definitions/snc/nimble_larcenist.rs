pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::RevealTargetHandChoose {
            kinds: ARTIFACT_KIND | INSTANT_OR_SORCERY,
            exile: true,
        }],
    }],
    ..CardRules::EMPTY
};
