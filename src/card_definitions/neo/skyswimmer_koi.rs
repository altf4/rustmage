pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ArtifactEntersYou,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDraw { skip: 2 },
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    }],
    ..CardRules::EMPTY
};
