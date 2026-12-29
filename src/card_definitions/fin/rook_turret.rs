// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDraw { skip: 2 },
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
