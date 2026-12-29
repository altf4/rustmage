// Authored from pinned Oracle and complete XMage sources; awaiting rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            other: true,
            ..ObjectTarget::ANY
        })),
        program: &[Instruction::RemoveUpToTargetCounters(3)],
    }],
    ..CardRules::EMPTY
};
