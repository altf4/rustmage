// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrDies,
        targets: one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PERMANENT,
        ])),
        program: &[Instruction::AddOneOfEachCounterKind],
    }],
    ..CardRules::EMPTY
};
